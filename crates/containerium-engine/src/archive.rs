use std::io::Cursor;
use std::io::Write;
use std::path::Path;

use anyhow::Context;

const MAX_COMPRESSED_ENTRY_BYTES: u64 = 512 * 1024 * 1024;

/// Wraps a single file's bytes into a tar archive whose only entry is
/// `name`, so the engine's directory-oriented archive upload receives
/// exactly that file at the destination directory.
pub fn pack_file(name: &str, contents: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut builder = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_size(contents.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    builder
        .append_data(&mut header, name, Cursor::new(contents))
        .context("packing file into tar")?;
    builder.into_inner().context("finalizing tar archive")
}

/// Extracts the first regular file entry from a tar archive produced by
/// the engine's download endpoint, returning its file name and bytes.
pub fn unpack_file(archive: &[u8]) -> anyhow::Result<(String, Vec<u8>)> {
    let mut reader = tar::Archive::new(Cursor::new(archive));
    for entry in reader.entries().context("reading tar entries")? {
        let mut entry = entry.context("reading tar entry")?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let name = entry
            .path()
            .context("reading tar entry path")?
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file")
            .to_owned();
        let mut contents = Vec::new();
        std::io::copy(&mut entry, &mut contents).context("extracting tar entry")?;
        return Ok((name, contents));
    }
    anyhow::bail!("archive contains no file")
}

/// Converts a tar archive returned by the engine's download endpoint into a
/// zip archive. A single-file archive becomes one entry named `name`; a
/// directory archive keeps its relative paths under `name/`.
pub fn zip_from_tar(archive: &[u8], name: &str, is_dir: bool) -> anyhow::Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let prefix = if is_dir {
        format!("{name}/")
    } else {
        name.to_owned()
    };
    let mut reader = tar::Archive::new(Cursor::new(archive));
    let mut found = false;
    for entry in reader.entries().context("reading tar entries")? {
        let mut entry = entry.context("reading tar entry")?;
        let entry_type = entry.header().entry_type();
        let raw_path = entry.path().context("reading tar entry path")?.into_owned();
        let normalized = normalize_entry_path(&raw_path.to_string_lossy());
        let stripped = if is_dir {
            normalized
                .strip_prefix(&format!("{name}/"))
                .or_else(|| (normalized == name).then_some(""))
                .unwrap_or(&normalized)
                .to_owned()
        } else {
            normalized
        };
        if entry_type.is_dir() {
            let dir = if stripped.is_empty() {
                format!("{prefix}/")
            } else {
                format!("{prefix}{stripped}/")
            };
            zip.add_directory(dir, options)
                .context("adding zip directory")?;
            continue;
        }
        if !entry_type.is_file() {
            continue;
        }
        let target = if is_dir {
            if stripped.is_empty() {
                anyhow::bail!("archive contains an unnamed file");
            }
            format!("{prefix}{stripped}")
        } else {
            name.to_owned()
        };
        let size = entry.size();
        let mut contents = Vec::with_capacity(size as usize);
        let copied = std::io::copy(&mut entry, &mut contents).context("extracting tar entry")?;
        if copied != size {
            anyhow::bail!("archive entry size mismatch: {stripped}");
        }
        zip.start_file(target, options).context("adding zip file")?;
        zip.write_all(&contents).context("writing zip entry")?;
        found = true;
    }
    if !found && is_dir {
        zip.add_directory(format!("{prefix}/"), options)
            .context("adding zip directory")?;
    }
    if !found && !is_dir {
        anyhow::bail!("archive contains no file");
    }
    let cursor = zip.finish().context("finalizing zip archive")?;
    Ok(cursor.into_inner())
}

fn normalize_entry_path(path: &str) -> String {
    let path = path.trim_start_matches("./").trim_start_matches('/');
    let parts: Vec<&str> = path
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    parts.join("/")
}

/// Extracts a zip archive into a fresh tar archive rooted at `prefix/`,
/// which is the form the engine's upload endpoint expects. Regular files
/// and directories are preserved; entries escaping the destination are
/// rejected.
pub fn tar_from_zip(archive: &[u8], prefix: &str) -> anyhow::Result<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive)).context("reading zip archive")?;
    let mut builder = tar::Builder::new(Vec::new());
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).context("reading zip entry")?;
        let name = file
            .name()
            .context("reading zip entry name")?
            .replace('\\', "/");
        let normalized = normalize_entry_path(&name);
        if normalized.is_empty() {
            continue;
        }
        if name.split('/').any(|part| part == "..") || name.starts_with('/') || name.contains(':') {
            anyhow::bail!("zip entry escapes destination: {name}");
        }
        if file.size() > MAX_COMPRESSED_ENTRY_BYTES {
            anyhow::bail!("zip entry too large: {name}");
        }
        let target = format!("{prefix}/{normalized}");
        let mut header = tar::Header::new_gnu();
        if file.is_dir() {
            header.set_entry_type(tar::EntryType::Directory);
            header.set_size(0);
            header.set_mode(0o755);
            header.set_cksum();
            builder
                .append_data(&mut header, format!("{target}/"), &[][..])
                .context("packing directory into tar")?;
            continue;
        }
        let mut contents = Vec::with_capacity(file.size() as usize);
        std::io::copy(&mut file, &mut contents).context("extracting zip entry")?;
        header.set_entry_type(tar::EntryType::Regular);
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, target, Cursor::new(contents))
            .context("packing file into tar")?;
    }
    builder.into_inner().context("finalizing tar archive")
}

/// Reverses `zip_from_tar`, extracting regular files and directories into
/// `destination`. Entries that would escape the destination are rejected.
pub fn unzip_to_dir(archive: &[u8], destination: &Path) -> anyhow::Result<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive))?;
    std::fs::create_dir_all(destination).context("creating extraction directory")?;
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).context("reading zip entry")?;
        let name = file
            .name()
            .context("reading zip entry name")?
            .replace('\\', "/");
        if file.size() > MAX_COMPRESSED_ENTRY_BYTES {
            anyhow::bail!("zip entry too large: {name}");
        }
        if name.split('/').any(|part| part == "..") || name.starts_with('/') || name.contains(':') {
            anyhow::bail!("zip entry escapes destination: {name}");
        }
        let out_path = destination.join(&name);
        if file.is_dir() {
            std::fs::create_dir_all(&out_path).context("creating zip directory")?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).context("creating zip parent directory")?;
        }
        let mut out = std::fs::File::create(&out_path).context("creating extracted file")?;
        std::io::copy(&mut file, &mut out).context("extracting zip entry")?;
    }
    Ok(())
}

/// Packs a local directory into a tar archive rooted at `name/`, matching
/// what the engine's upload endpoint expects. Symlinks are followed so the
/// container receives regular files; unreadable entries fail the upload.
pub fn pack_dir(name: &str, source: &Path) -> anyhow::Result<Vec<u8>> {
    let mut builder = tar::Builder::new(Vec::new());
    builder.follow_symlinks(true);
    builder
        .append_dir_all(name, source)
        .with_context(|| format!("packing directory {}", source.display()))?;
    builder.into_inner().context("finalizing tar archive")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_and_unpack_roundtrip() {
        let packed = pack_file("hello.txt", b"hello world").unwrap();
        let (name, contents) = unpack_file(&packed).unwrap();
        assert_eq!(name, "hello.txt");
        assert_eq!(contents, b"hello world");
    }

    #[test]
    fn unpack_rejects_archive_without_files() {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Directory);
        header.set_size(0);
        header.set_mode(0o755);
        header.set_cksum();
        builder.append_data(&mut header, "dir/", &[][..]).unwrap();
        let dir_only = builder.into_inner().unwrap();
        assert!(unpack_file(&dir_only).is_err());
    }

    fn dir_tar() -> Vec<u8> {
        fn header(kind: tar::EntryType, size: u64) -> tar::Header {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(kind);
            header.set_size(size);
            header.set_mode(0o755);
            header.set_cksum();
            header
        }
        let mut builder = tar::Builder::new(Vec::new());
        builder
            .append_data(&mut header(tar::EntryType::Directory, 0), "sub/", &[][..])
            .unwrap();
        builder
            .append_data(
                &mut header(tar::EntryType::Regular, 3),
                "sub/data.txt",
                &b"abc"[..],
            )
            .unwrap();
        builder.into_inner().unwrap()
    }

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "containerium-archive-{label}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn zip_from_directory_tar_keeps_relative_paths() {
        let tar = dir_tar();
        let zipped = zip_from_tar(&tar, "logs", true).unwrap();
        let dir = temp_dir("zip-dir");
        unzip_to_dir(&zipped, &dir).unwrap();
        assert_eq!(
            std::fs::read(dir.join("logs/sub/data.txt")).unwrap(),
            b"abc"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn zip_from_single_file_tar_uses_requested_name() {
        let packed = pack_file("hello.txt", b"hello world").unwrap();
        let zipped = zip_from_tar(&packed, "renamed.txt", false).unwrap();
        let dir = temp_dir("zip-file");
        unzip_to_dir(&zipped, &dir).unwrap();
        assert_eq!(
            std::fs::read(dir.join("renamed.txt")).unwrap(),
            b"hello world"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unzip_rejects_path_traversal() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("../evil.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"boom").unwrap();
        let archive = zip.finish().unwrap().into_inner();
        let dir = temp_dir("escape");
        assert!(unzip_to_dir(&archive, &dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unzip_to_dir_roundtrip() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.add_directory("folder/", options).unwrap();
        zip.start_file("folder/a.txt", options).unwrap();
        zip.write_all(b"one").unwrap();
        zip.start_file("folder/b.txt", options).unwrap();
        zip.write_all(b"two").unwrap();
        let archive = zip.finish().unwrap().into_inner();
        let dir = temp_dir("unzip-roundtrip");
        unzip_to_dir(&archive, &dir).unwrap();
        assert_eq!(std::fs::read(dir.join("folder/a.txt")).unwrap(), b"one");
        assert_eq!(std::fs::read(dir.join("folder/b.txt")).unwrap(), b"two");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tar_from_zip_roundtrips_through_zip_from_tar() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.add_directory("sub/", options).unwrap();
        zip.start_file("sub/data.txt", options).unwrap();
        zip.write_all(b"abc").unwrap();
        let archive = zip.finish().unwrap().into_inner();

        let tar = tar_from_zip(&archive, "logs").unwrap();
        let zipped = zip_from_tar(&tar, "logs", true).unwrap();
        let dir = temp_dir("zip-tar-zip");
        unzip_to_dir(&zipped, &dir).unwrap();
        assert_eq!(
            std::fs::read(dir.join("logs/sub/data.txt")).unwrap(),
            b"abc"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tar_from_zip_rejects_path_traversal() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("../evil.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"boom").unwrap();
        let archive = zip.finish().unwrap().into_inner();
        assert!(tar_from_zip(&archive, "folder").is_err());
    }

    #[test]
    fn pack_dir_preserves_tree_under_name() {
        let source = temp_dir("pack-src");
        std::fs::create_dir_all(source.join("nested")).unwrap();
        std::fs::write(source.join("a.txt"), b"one").unwrap();
        std::fs::write(source.join("nested/b.txt"), b"two").unwrap();

        let tar = pack_dir("myfolder", &source).unwrap();
        let zipped = zip_from_tar(&tar, "myfolder", true).unwrap();
        let dir = temp_dir("pack-out");
        unzip_to_dir(&zipped, &dir).unwrap();
        assert_eq!(std::fs::read(dir.join("myfolder/a.txt")).unwrap(), b"one");
        assert_eq!(
            std::fs::read(dir.join("myfolder/nested/b.txt")).unwrap(),
            b"two"
        );
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&source).unwrap();
    }
}
