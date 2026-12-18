//! One bounded open path for direct opens, previews, reloads and session restore.

use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;

use super::{Buffer, DecodeError, Encoding, encoding};
use crate::binary_detect::{BINARY_SCAN_LEN, looks_binary};
use crate::huge_file::{HugeFilePolicy, classify};

// Retain the 100 MiB benchmark workload. Larger documents need a paged
// reader. Reject them entirely rather than exposing a writable prefix.
const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;
// A single line can be copied and shaped in its entirety by the viewport.
const MAX_LINE_BYTES: usize = 1024 * 1024;

impl Buffer {
    /// Opens with the default read-only threshold, including on reload.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::open_with_policy(path, HugeFilePolicy::default())
    }

    /// Returns the complete document or an error. Classify before decoding,
    /// never read more than the original length plus one sentinel byte, and
    /// reject detectable changes made while reading.
    pub fn open_with_policy(path: impl AsRef<Path>, policy: HugeFilePolicy) -> io::Result<Self> {
        let (text, encoding, huge) = read_document(path.as_ref(), Some(policy))?;
        let mut buffer = Self::from_decoded(text, encoding);
        buffer.huge_file_mode = huge;
        Ok(buffer)
    }

    /// Reads text for background operations (diff, symbol extraction)
    /// that must skip huge files entirely. Does not construct a rope.
    pub fn read_small_text(path: impl AsRef<Path>) -> io::Result<String> {
        read_document(path.as_ref(), None).map(|(text, _, _)| text)
    }
}

/// A policy opts into displaying large files in read-only mode.
fn read_document(
    path: &Path,
    policy: Option<HugeFilePolicy>,
) -> io::Result<(String, Encoding, bool)> {
    // Opening a FIFO for reading could otherwise block a worker forever.
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }
    let mut file = File::open(path)?;
    let before = file.metadata()?;
    if !before.is_file() || before.len() > MAX_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "open cancelled: expected a regular file no larger than 128 MiB",
        ));
    }
    let huge = classify(before.len(), policy.unwrap_or_default()).is_huge();
    if huge && policy.is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "large file is read-only",
        ));
    }
    let bytes = read_snapshot(&mut file, &before, path)?;
    let (text, encoding) = encoding::decode_owned(bytes).map_err(invalid)?;
    if text.contains('\0') {
        return Err(invalid(DecodeError::Binary));
    }
    if text.len() > MAX_LINE_BYTES
        && text
            .split(['\r', '\n'])
            .any(|line| line.len() > MAX_LINE_BYTES)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "open cancelled: a line exceeds 1 MiB",
        ));
    }
    Ok((text, encoding, huge))
}

fn invalid(error: DecodeError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

fn read_snapshot(file: &mut File, before: &Metadata, path: &Path) -> io::Result<Vec<u8>> {
    let len = before.len() as usize;
    let prefix = len.min(BINARY_SCAN_LEN);
    let mut bytes = vec![0; prefix];
    file.read_exact(&mut bytes)?;
    // UTF-16 text also contains NUL bytes. Keep BOMs and plausible BOM-less
    // text eligible for full validation, even across a split surrogate pair.
    if looks_binary(&bytes) && !encoding::may_be_utf16(&bytes) {
        return Err(invalid(DecodeError::Binary));
    }
    bytes.reserve_exact(len + 1 - prefix);
    file.take((len - prefix) as u64 + 1)
        .read_to_end(&mut bytes)?;
    let after = fs::metadata(path)?;
    if bytes.len() != len || changed(before, &after) {
        return Err(io::Error::other("file changed while opening; retry"));
    }
    Ok(bytes)
}

fn changed(before: &Metadata, after: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if before.dev() != after.dev() || before.ino() != after.ino() {
            return true;
        }
    }
    before.len() != after.len() || before.modified().ok() != after.modified().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::Encoding;

    #[test]
    fn refuses_a_sparse_gibibyte_before_reading_the_prefix() {
        let file = tempfile::NamedTempFile::new().unwrap();
        file.as_file().set_len(1 << 30).unwrap();
        let err = Buffer::open(file.path()).unwrap_err();
        assert!(err.to_string().contains("128 MiB"));
        assert_eq!(file.as_file().metadata().unwrap().len(), 1 << 30);
    }

    #[test]
    fn background_read_skips_large_documents_before_decoding() {
        let file = tempfile::NamedTempFile::new().unwrap();
        fs::write(file.path(), b"hello").unwrap();
        assert_eq!(Buffer::read_small_text(file.path()).unwrap(), "hello");
        file.as_file()
            .set_len(crate::huge_file::DEFAULT_THRESHOLD_BYTES)
            .unwrap();
        let err = Buffer::read_small_text(file.path()).unwrap_err();
        assert!(err.to_string().contains("read-only"));
    }

    #[test]
    fn refuses_a_pathological_line_but_accepts_multiple_bounded_lines() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let mut bytes = vec![b'x'; MAX_LINE_BYTES + 1];
        fs::write(file.path(), &bytes).unwrap();
        let err = Buffer::open(file.path()).unwrap_err();
        assert!(err.to_string().contains("line exceeds"));
        bytes[MAX_LINE_BYTES] = b'\r';
        bytes.extend_from_slice(b"tail");
        fs::write(file.path(), &bytes).unwrap();
        assert_eq!(Buffer::open(file.path()).unwrap().text().as_bytes(), bytes);
    }

    #[test]
    fn malformed_unicode_and_late_nuls_never_become_editable_text() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let mut late = vec![b'x'; BINARY_SCAN_LEN];
        late.push(0);
        for bytes in [
            vec![0xef, 0xbb, 0xbf, 0xff],
            vec![0xfe, 0xff, 0xdc, 0],
            late,
        ] {
            fs::write(file.path(), &bytes).unwrap();
            let err = Buffer::open(file.path()).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            assert_eq!(fs::read(file.path()).unwrap(), bytes);
        }
    }

    #[test]
    fn utf16_can_split_a_surrogate_pair_at_the_binary_scan_boundary() {
        let file = tempfile::NamedTempFile::new().unwrap();
        for encoding in [Encoding::Utf16Le, Encoding::Utf16BeNoBom] {
            let bom = usize::from(encoding == Encoding::Utf16Le);
            let text = "a".repeat(BINARY_SCAN_LEN / 2 - 1 - bom) + "🙂";
            let bytes = encoding::encode(&text, encoding);
            fs::write(file.path(), &bytes).unwrap();
            let buffer = Buffer::open(file.path()).unwrap();
            assert_eq!(buffer.text(), text);
            buffer.save(file.path()).unwrap();
            assert_eq!(fs::read(file.path()).unwrap(), bytes);
        }
    }

    #[test]
    fn growth_or_shrinkage_after_classification_aborts_instead_of_truncating() {
        let file = tempfile::NamedTempFile::new().unwrap();
        for replacement in ["larger than expected", ""] {
            fs::write(file.path(), b"old").unwrap();
            let mut reader = File::open(file.path()).unwrap();
            let before = reader.metadata().unwrap();
            fs::write(file.path(), replacement).unwrap();
            assert!(read_snapshot(&mut reader, &before, file.path()).is_err());
            assert_eq!(fs::read_to_string(file.path()).unwrap(), replacement);
        }
    }

    #[cfg(unix)]
    #[test]
    fn replacement_by_a_same_size_file_is_detected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("input");
        let replacement = dir.path().join("replacement");
        fs::write(&path, "old").unwrap();
        let mut reader = File::open(&path).unwrap();
        let before = reader.metadata().unwrap();
        fs::write(&replacement, "new").unwrap();
        fs::rename(replacement, &path).unwrap();
        assert!(read_snapshot(&mut reader, &before, &path).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "new");
    }

    #[test]
    fn huge_buffers_cannot_overwrite_the_source_or_save_as_another_file() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        let other = dir.path().join("other");
        fs::write(&source, "a\nb\n").unwrap();
        let mut buffer = Buffer::open_with_policy(&source, HugeFilePolicy::new(4)).unwrap();
        assert!(buffer.is_huge_file_mode());
        // Even a direct use of the internal editing primitive must not allow a write.
        buffer.delete(1..4);
        for target in [&source, &other] {
            let err = buffer.save(target).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        }
        assert_eq!(fs::read_to_string(&source).unwrap(), "a\nb\n");
        assert!(!other.exists());
        assert!(!source.with_extension("bak").exists());
    }
}
