use std::path::Path;

#[cfg(any(target_os = "motor", test))]
use std::{
    io::{self, Read},
    ops::Deref,
};

/// An owned snapshot of a pack or index file on Motor OS.
#[cfg(any(target_os = "motor", test))]
#[derive(Debug)]
pub struct MMap(Vec<u8>);

#[cfg(any(target_os = "motor", test))]
impl Deref for MMap {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(any(target_os = "motor", test))]
fn read_file(mut reader: impl Read, len: usize) -> io::Result<MMap> {
    let mut data = Vec::new();
    data.try_reserve_exact(len)
        .map_err(|source| io::Error::new(io::ErrorKind::OutOfMemory, source))?;
    data.resize(len, 0);
    reader.read_exact(&mut data)?;
    if reader.read(&mut [0])? != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "native pack file grew while it was read",
        ));
    }
    Ok(MMap(data))
}

#[cfg(target_os = "motor")]
pub fn read_only(path: &Path) -> std::io::Result<crate::MMap> {
    let file = std::fs::File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "native pack input is not a regular file",
        ));
    }
    let len = usize::try_from(metadata.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "native pack file length does not fit in memory",
        )
    })?;
    read_file(file, len)
}

#[cfg(not(target_os = "motor"))]
pub fn read_only(path: &Path) -> std::io::Result<crate::MMap> {
    let file = std::fs::File::open(path)?;
    // SAFETY: we have to take the risk of somebody changing the file underneath. Git never writes into the same file.
    #[expect(unsafe_code)]
    unsafe {
        memmap2::MmapOptions::new().map_copy_read_only(&file)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Cursor};

    use super::read_file;

    #[test]
    fn native_reads_require_the_observed_file_length() -> io::Result<()> {
        assert_eq!(&*read_file(Cursor::new(b"pack"), 4)?, b"pack");
        assert_eq!(
            read_file(Cursor::new(vec![0; 7]), 8)
                .expect_err("a short read must fail")
                .kind(),
            io::ErrorKind::UnexpectedEof
        );
        assert_eq!(
            read_file(Cursor::new(vec![0; 9]), 8)
                .expect_err("growth after metadata inspection must fail")
                .kind(),
            io::ErrorKind::InvalidData
        );
        Ok(())
    }
}
