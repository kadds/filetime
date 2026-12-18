use crate::FileTime;
use std::fs::{self, File, FileTimes};
use std::io;
use std::path::Path;
use std::os::naos::fs::MetadataExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn system_time(time: FileTime) -> SystemTime {
    let secs = time.unix_seconds();
    let nanos = Duration::from_nanos(time.nanoseconds() as u64);
    if secs >= 0 {
        UNIX_EPOCH + Duration::from_secs(secs as u64) + nanos
    } else {
        UNIX_EPOCH - Duration::from_secs(secs.unsigned_abs()) + nanos
    }
}

pub fn open(p: &Path) -> io::Result<File> {
    fs::OpenOptions::new()
        .write(true)
        .open(p)
        .or_else(|_| File::open(p))
}

pub fn set_file_handle_times(f: &File, atime: Option<FileTime>, mtime: Option<FileTime>) -> io::Result<()> {
    let mut times = FileTimes::new();
    if let Some(time) = atime {
        times = times.set_accessed(system_time(time));
    }
    if let Some(time) = mtime {
        times = times.set_modified(system_time(time));
    }
    f.set_times(times)
}

pub fn set_file_times(p: &Path, atime: FileTime, mtime: FileTime) -> io::Result<()> {
    std::os::naos::fs::set_times(p, FileTimes::new().set_accessed(system_time(atime)).set_modified(system_time(mtime)), false)
}

pub fn set_file_mtime(p: &Path, mtime: FileTime) -> io::Result<()> {
    std::os::naos::fs::set_times(p, FileTimes::new().set_modified(system_time(mtime)), false)
}

pub fn set_file_atime(p: &Path, atime: FileTime) -> io::Result<()> {
    std::os::naos::fs::set_times(p, FileTimes::new().set_accessed(system_time(atime)), false)
}

pub fn set_symlink_file_times(p: &Path, atime: FileTime, mtime: FileTime) -> io::Result<()> {
    std::os::naos::fs::set_times(p, FileTimes::new().set_accessed(system_time(atime)).set_modified(system_time(mtime)), true)
}

pub fn from_last_modification_time(meta: &fs::Metadata) -> FileTime {
    FileTime::from_unix_time(meta.mtime(), meta.mtime_nsec() as u32)
}

pub fn from_last_access_time(meta: &fs::Metadata) -> FileTime {
    FileTime::from_unix_time(meta.atime(), meta.atime_nsec() as u32)
}

pub fn from_creation_time(meta: &fs::Metadata) -> Option<FileTime> {
    meta.created().ok().map(FileTime::from_system_time)
}
