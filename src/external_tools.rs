use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;

/// Console tools run as background workers of the native desktop window.
pub(crate) fn command(program: impl AsRef<OsStr>) -> Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = Command::new(program);
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new(program)
    }
}

#[cfg(unix)]
const STANDARD_DIRS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"];
#[cfg(not(unix))]
const STANDARD_DIRS: &[&str] = &[];

pub(crate) fn find(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH");
    let directories = STANDARD_DIRS
        .iter()
        .map(PathBuf::from)
        .chain(path.as_deref().into_iter().flat_map(env::split_paths));
    find_in_paths(name, directories)
}

fn find_in_paths(name: &str, directories: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    let file_name = format!("{name}{}", env::consts::EXE_SUFFIX);
    directories
        .map(|directory| directory.join(&file_name))
        .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::SystemTime;

    struct TestDir(PathBuf);

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn finds_ffmpeg_and_ffprobe_in_a_path_entry_with_spaces()
    -> Result<(), Box<dyn std::error::Error>> {
        let timestamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
        let root = env::temp_dir().join(format!(
            "Polymath tools {} {}",
            std::process::id(),
            timestamp.as_nanos()
        ));
        fs::create_dir(&root)?;
        let root = TestDir(root);
        let first = root.0.join("First directory");
        let second = root.0.join("Second directory");
        fs::create_dir(&first)?;
        fs::create_dir(&second)?;

        let (ffmpeg, ffprobe) = if cfg!(windows) {
            ("ffmpeg.exe", "ffprobe.exe")
        } else {
            ("ffmpeg", "ffprobe")
        };
        fs::create_dir(first.join(ffmpeg))?;
        fs::File::create(second.join(ffmpeg))?;
        fs::File::create(first.join(ffprobe))?;
        fs::File::create(second.join(ffprobe))?;

        let path = env::join_paths([&first, &second])?;
        assert_eq!(
            find_in_paths("ffmpeg", env::split_paths(&path)),
            Some(second.join(ffmpeg))
        );
        assert_eq!(
            find_in_paths("ffprobe", env::split_paths(&path)),
            Some(first.join(ffprobe))
        );
        assert_eq!(find_in_paths("missing", env::split_paths(&path)), None);
        Ok(())
    }
}
