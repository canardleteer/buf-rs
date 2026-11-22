//! Authenticated release metadata, committed as one atomic cache entry.
use super::{
    BUF_MINISIGN_PUBLIC_KEY_B64, parse_sha256_list, sha256_hex, verify_minisign_signature,
};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::Path,
};

const MAX_METADATA: usize = 4 * 1024 * 1024;

/// Reverify cached signatures on every use. A warm slot never calls `download`.
/// Corruption fails closed, including online; remove the named cache entry to repair it.
pub fn checksums(
    slot: &Path,
    release_base: &str,
    offline: bool,
    allow_legacy: bool,
    download: &mut impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<HashMap<String, String>, String> {
    let path = slot.join(format!(
        "metadata-{}.bin",
        sha256_hex(release_base.as_bytes())
    ));
    match read_cache(&path) {
        Ok(bytes) => decode(&bytes, allow_legacy).map_err(|error| {
            format!(
                "invalid authenticated metadata cache {}: {error}",
                path.display()
            )
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if offline {
                return Err(format!(
                    "CARGO_NET_OFFLINE: authenticated metadata cache missing: {}",
                    path.display()
                ));
            }
            let data = download(&format!("{release_base}sha256.txt"))?;
            let signature = download(&format!("{release_base}sha256.txt.minisig"))?;
            let mut bytes = (data.len() as u64).to_le_bytes().to_vec();
            bytes.extend_from_slice(&data);
            bytes.extend_from_slice(&signature);
            let checksums = decode(&bytes, allow_legacy)?;
            // A unique create_new temporary plus rename publishes the pair together,
            // even when a peer finished waiting for the older slot lock.
            let mut attempt = 0u64;
            let (temporary, mut file) = loop {
                let temporary =
                    slot.join(format!(".metadata-{}-{attempt}.part", std::process::id()));
                match fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&temporary)
                {
                    Ok(file) => break (temporary, file),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => attempt += 1,
                    Err(error) => return Err(format!("create metadata temporary: {error}")),
                }
            };
            let result = (|| {
                file.write_all(&bytes)?;
                file.sync_all()?;
                drop(file);
                fs::rename(&temporary, &path)
            })();
            if result.is_err() {
                let _ = fs::remove_file(&temporary);
            }
            result.map_err(|error| format!("commit metadata cache {}: {error}", path.display()))?;
            Ok(checksums)
        }
        Err(error) => Err(format!("read metadata cache {}: {error}", path.display())),
    }
}

fn read_cache(path: &Path) -> std::io::Result<Vec<u8>> {
    let before = fs::symlink_metadata(path)?;
    if !before.is_file() || before.len() > MAX_METADATA as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "metadata cache is nonregular or oversized",
        ));
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "metadata cache is nonregular",
        ));
    }
    let mut bytes = Vec::new();
    file.take(MAX_METADATA as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn decode(bytes: &[u8], allow_legacy: bool) -> Result<HashMap<String, String>, String> {
    if bytes.len() > MAX_METADATA || bytes.len() < 8 {
        return Err("invalid metadata size".into());
    }
    let length = usize::try_from(u64::from_le_bytes(bytes[..8].try_into().unwrap()))
        .map_err(|_| "metadata length overflow")?;
    let body = &bytes[8..];
    if length >= body.len() {
        return Err("truncated metadata pair".into());
    }
    let (data, signature) = body.split_at(length);
    let signature = std::str::from_utf8(signature).map_err(|error| error.to_string())?;
    verify_minisign_signature(data, signature, BUF_MINISIGN_PUBLIC_KEY_B64, allow_legacy)?;
    parse_sha256_list(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fn slot() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "buf-metadata-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }
    fn fixture(url: &str) -> Result<Vec<u8>, String> {
        let text = if url.ends_with(".minisig") {
            include_str!("test_fixtures/v1_69_0_sha256.txt.minisig")
        } else {
            include_str!("test_fixtures/v1_69_0_sha256.txt")
        };
        Ok(text.replace("\r\n", "\n").into_bytes())
    }
    #[test]
    fn warm_and_offline_reads_never_download_and_corruption_fails_closed() {
        let slot = slot();
        let cold = checksums(&slot, "fixture/", false, false, &mut fixture).unwrap();
        for offline in [false, true] {
            assert_eq!(
                cold,
                checksums(&slot, "fixture/", offline, false, &mut |_| panic!(
                    "warm network request"
                ))
                .unwrap()
            );
        }
        let path = fs::read_dir(&slot).unwrap().next().unwrap().unwrap().path();
        let mut bytes = fs::read(&path).unwrap();
        bytes[20] ^= 1;
        fs::write(path, bytes).unwrap();
        for offline in [false, true] {
            assert!(
                checksums(&slot, "fixture/", offline, false, &mut |_| panic!(
                    "corrupt cache downloaded"
                ))
                .unwrap_err()
                .contains("invalid authenticated")
            );
        }
        assert!(
            checksums(&slot, "other/", true, false, &mut |_| panic!(
                "offline request"
            ))
            .unwrap_err()
            .contains("cache missing")
        );
        fs::remove_dir_all(slot).unwrap();
    }
    #[test]
    fn concurrent_writers_publish_a_complete_verified_pair() {
        let slot = slot();
        std::thread::scope(|scope| {
            for _ in 0..8 {
                let slot = &slot;
                scope.spawn(move || {
                    checksums(slot, "fixture/", false, false, &mut fixture).unwrap()
                });
            }
        });
        checksums(&slot, "fixture/", true, false, &mut |_| panic!("network")).unwrap();
        assert_eq!(fs::read_dir(&slot).unwrap().count(), 1);
        fs::remove_dir_all(slot).unwrap();
    }
    #[test]
    fn oversized_and_nonregular_caches_fail_without_opening_or_downloading() {
        let slot = slot();
        let path = slot.join(format!("metadata-{}.bin", sha256_hex(b"fixture/")));
        fs::File::create(&path)
            .unwrap()
            .set_len(MAX_METADATA as u64 + 1)
            .unwrap();
        assert!(checksums(&slot, "fixture/", true, false, &mut |_| panic!("network")).is_err());
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(checksums(&slot, "fixture/", true, false, &mut |_| panic!("network")).is_err());
        fs::remove_dir(&path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
            // SAFETY: a valid terminated path in this test's private directory.
            assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            assert!(checksums(&slot, "fixture/", true, false, &mut |_| panic!("network")).is_err());
        }
        fs::remove_dir_all(slot).unwrap();
    }
    #[test]
    fn malformed_and_failed_downloads_publish_nothing() {
        let slot = slot();
        for mut download in [
            fixture as fn(&str) -> Result<Vec<u8>, String>,
            |_| Err("unavailable".into()),
            |_| Ok(vec![0; 100]),
        ] {
            let base = "bad/";
            if checksums(&slot, base, false, false, &mut download).is_ok() {
                // The signed fixture is valid; remove it before the negative cases.
                for file in fs::read_dir(&slot).unwrap() {
                    fs::remove_file(file.unwrap().path()).unwrap();
                }
            } else {
                assert_eq!(fs::read_dir(&slot).unwrap().count(), 0);
            }
        }
        fs::remove_dir_all(slot).unwrap();
    }
}
