//! lineage-idevice: files that are signed for one phone and that Android needs from
//! its iOS, copied while the app is signed in there on the way to an install.
//! They are kept in the cache's private folder, by the phone's ECID, and go to
//! the phone as its own private firmware. They never leave this computer
//! otherwise.
use orchard_cache::{Code, Error, Result};
use std::path::{Path, PathBuf};

struct OwnFiles {
    board: &'static str,
    /// The folder in iOS and the names in it.
    from: &'static str,
    names: &'static str,
    /// Where the image's finishing step looks for them.
    to: &'static str,
}

/// The iPhone 5 (GSM)'s modem programs and their ticket: without them the
/// modem starts nothing.
const OWN_FILES: &[OwnFiles] =
    &[OwnFiles { board: "n41", from: "/usr/local/standalone/firmware/Baseband/Mav5", names: "*.mbn bbticket.der", to: "lib/firmware/own/modem" }];

/// More than any phone's modem programs.
const MOST: usize = 200 << 20;

fn of(board: &str) -> Option<&'static OwnFiles> {
    OWN_FILES.iter().find(|f| f.board == board)
}

fn place(cache: &Path, board: &str, ecid: &str) -> PathBuf {
    cache.join("private").join(format!("own-{board}-{}.tar", crate::ecid_key(ecid)))
}

/// Copies them from iOS with `run` (a script to what it prints). An install
/// goes on without them, so what goes wrong is only logged.
pub fn copy(cache: &Path, board: &str, ecid: &str, say: &dyn Fn(&str), run: &dyn Fn(&str) -> Result<Vec<u8>>) {
    let Some(own) = of(board) else { return };
    say("Copying this phone's own modem files from iOS");
    let copied = run(&format!("cd {} && tar -cf - {}", own.from, own.names)).and_then(|tar| {
        let count = unpack(own, &tar)?.len();
        keep(&place(cache, board, ecid), &tar)?;
        Ok((count, tar.len()))
    });
    match copied {
        Ok((count, bytes)) => orchard_cache::note!("{} own files: {count} copied from iOS, {bytes} bytes", crate::install::stamp()),
        Err(e) => orchard_cache::note!("{} own files: not copied from iOS: {e}", crate::install::stamp()),
    }
}

/// The ones kept for this phone, as firmware files; none when there are none.
pub fn kept(cache: &Path, board: &str, ecid: &str) -> Vec<(String, Vec<u8>)> {
    let Some(own) = of(board) else { return Vec::new() };
    match std::fs::read(place(cache, board, ecid)) {
        Ok(tar) => unpack(own, &tar).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn unpack(own: &OwnFiles, tar: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    if tar.len() > MOST {
        return Err(Error::new(Code::TooLarge, "more than a phone's own files"));
    }
    let mut files = Vec::new();
    for file in orchard_formats::tar::read(tar)?.files {
        let name = file.path.trim_start_matches("./");
        if name.is_empty() || name.starts_with('.') || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) {
            return Err(Error::new(Code::Format, "an unexpected name among the phone's own files"));
        }
        files.push((format!("{}/{name}", own.to), file.data.to_vec()));
    }
    if files.is_empty() {
        return Err(Error::new(Code::NotFound, "none are there"));
    }
    Ok(files)
}

fn keep(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let dir = path.parent().expect("in a folder");
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    // Made readable by the user alone, and named only once it is whole.
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(bytes)?;
    file.persist(path).map_err(|e| Error::from(e.error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tar(names: &[&str]) -> Vec<u8> {
        let files: Vec<orchard_formats::tar::Entry> = names.iter().map(|n| orchard_formats::tar::Entry { path: n, mode: 0o644, data: b"x" }).collect();
        orchard_formats::tar::write(&files).unwrap()
    }

    #[test]
    fn a_phones_files_are_kept_for_that_phone_only() {
        let dir = tempfile::tempdir().unwrap();
        copy(dir.path(), "n41", "0x1a", &|_| {}, &|script| {
            assert!(script.starts_with("cd /usr/local/standalone/firmware/Baseband/Mav5 && tar "));
            Ok(tar(&["amss.mbn", "bbticket.der"]))
        });
        let names: Vec<String> = kept(dir.path(), "n41", "1A").into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["lib/firmware/own/modem/amss.mbn", "lib/firmware/own/modem/bbticket.der"]);
        assert!(kept(dir.path(), "n41", "0x2b").is_empty());
        assert!(kept(dir.path(), "n42", "0x1a").is_empty());
    }

    #[test]
    fn a_failed_copy_or_a_strange_name_keeps_nothing() {
        let dir = tempfile::tempdir().unwrap();
        copy(dir.path(), "n41", "0x1a", &|_| {}, &|_| Err(Error::new(Code::NotFound, "no")));
        copy(dir.path(), "n41", "0x1a", &|_| {}, &|_| Ok(tar(&["../x"])));
        copy(dir.path(), "n41", "0x1a", &|_| {}, &|_| Ok(tar(&[])));
        assert!(kept(dir.path(), "n41", "0x1a").is_empty());
    }
}
