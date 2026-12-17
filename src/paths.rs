use std::path::PathBuf;

fn roaming() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Folder for the new SQLite file: `--data <dir>` wins, else %APPDATA%\Baraban2.
pub fn data_dir(args: &[String]) -> PathBuf {
    flag(args, "--data").map(PathBuf::from).unwrap_or_else(|| roaming().join("Baraban2"))
}

pub fn db_file(args: &[String]) -> PathBuf {
    data_dir(args).join("baraban.db")
}

/// Where the old Electron/Postgres app kept its data.
pub fn old_dir() -> PathBuf {
    roaming().join("baraban")
}

pub fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}
