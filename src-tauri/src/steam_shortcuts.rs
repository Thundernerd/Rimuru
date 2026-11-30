//! Adding non-Steam game shortcuts: Steam's binary `shortcuts.vdf` and finding Steam's folders.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ShortcutError {
    #[error("Steam isn't installed, or Rimuru couldn't find it")]
    SteamNotFound,

    #[error("Steam has no user folders yet; sign in to Steam once first")]
    NoUsers,

    #[error("choose the game's executable first")]
    NoExecutable,

    #[error("shortcuts.vdf isn't in a format Rimuru understands, so it was left alone: {0}")]
    Parse(String),

    #[error(transparent)]
    Io(#[from] io::Error),
}

impl ShortcutError {
    pub fn kind(&self) -> &'static str {
        match self {
            ShortcutError::SteamNotFound => "steam_not_found",
            ShortcutError::NoUsers => "steam_no_users",
            ShortcutError::NoExecutable => "steam_no_executable",
            ShortcutError::Parse(_) => "steam_shortcuts_parse",
            ShortcutError::Io(_) => "io",
        }
    }
}

type Result<T> = std::result::Result<T, ShortcutError>;

/// A node of Steam's binary VDF. Strings are kept as read so unknown fields round-trip.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Map(Vec<(String, Node)>),
    Str(String),
    Int(i32),
    Long(u64),
}

const T_MAP: u8 = 0;
const T_STR: u8 = 1;
const T_INT: u8 = 2;
const T_LONG: u8 = 7;
const T_END: u8 = 8;

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8> {
        let b = *self.bytes.get(self.pos).ok_or_else(|| eof())?;
        self.pos += 1;
        Ok(b)
    }

    fn take(&mut self, n: usize) -> Result<&[u8]> {
        let end = self.pos.checked_add(n).filter(|&e| e <= self.bytes.len());
        let end = end.ok_or_else(|| eof())?;
        let out = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(out)
    }

    fn string(&mut self) -> Result<String> {
        let rest = &self.bytes[self.pos..];
        let len = rest.iter().position(|&b| b == 0).ok_or_else(|| eof())?;
        let s = std::str::from_utf8(&rest[..len])
            .map_err(|_| ShortcutError::Parse("text isn't UTF-8".into()))?
            .to_string();
        self.pos += len + 1;
        Ok(s)
    }

    fn map(&mut self) -> Result<Vec<(String, Node)>> {
        let mut out = Vec::new();
        loop {
            let t = self.byte()?;
            if t == T_END {
                return Ok(out);
            }
            let key = self.string()?;
            let node = match t {
                T_MAP => Node::Map(self.map()?),
                T_STR => Node::Str(self.string()?),
                T_INT => Node::Int(i32::from_le_bytes(self.take(4)?.try_into().unwrap())),
                T_LONG => Node::Long(u64::from_le_bytes(self.take(8)?.try_into().unwrap())),
                other => return Err(ShortcutError::Parse(format!("unknown field type {other}"))),
            };
            out.push((key, node));
        }
    }
}

fn eof() -> ShortcutError {
    ShortcutError::Parse("the file ends too early".into())
}

/// Parses a binary VDF file into its top-level fields.
pub fn parse(bytes: &[u8]) -> Result<Vec<(String, Node)>> {
    Reader { bytes, pos: 0 }.map()
}

fn write_map(out: &mut Vec<u8>, map: &[(String, Node)]) {
    for (key, node) in map {
        out.push(match node {
            Node::Map(_) => T_MAP,
            Node::Str(_) => T_STR,
            Node::Int(_) => T_INT,
            Node::Long(_) => T_LONG,
        });
        out.extend_from_slice(key.as_bytes());
        out.push(0);
        match node {
            Node::Map(m) => write_map(out, m),
            Node::Str(s) => {
                out.extend_from_slice(s.as_bytes());
                out.push(0);
            }
            Node::Int(i) => out.extend_from_slice(&i.to_le_bytes()),
            Node::Long(l) => out.extend_from_slice(&l.to_le_bytes()),
        }
    }
    out.push(T_END);
}

/// Writes top-level fields as a binary VDF file.
pub fn serialize(root: &[(String, Node)]) -> Vec<u8> {
    let mut out = Vec::new();
    write_map(&mut out, root);
    out
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// The id Steam gives a non-Steam shortcut, and the one its grid artwork is named after.
pub fn shortcut_app_id(quoted_exe: &str, name: &str) -> u32 {
    crc32(format!("{quoted_exe}{name}").as_bytes()) | 0x8000_0000
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Added {
    Added { app_id: u32 },
    AlreadyPresent,
}

fn quoted(path: &str) -> String {
    format!("\"{path}\"")
}

fn same_exe(a: &str, b: &str) -> bool {
    a.trim_matches('"').eq_ignore_ascii_case(b.trim_matches('"'))
}

fn field<'a>(entry: &'a [(String, Node)], name: &str) -> Option<&'a Node> {
    entry.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, n)| n)
}

/// Adds a shortcut to the parsed file unless one with the same executable exists.
pub fn add_shortcut(root: &mut Vec<(String, Node)>, name: &str, exe: &str, start_dir: &str) -> Added {
    if !root.iter().any(|(k, _)| k.eq_ignore_ascii_case("shortcuts")) {
        root.push(("shortcuts".into(), Node::Map(Vec::new())));
    }
    let Some(Node::Map(entries)) = root
        .iter_mut()
        .find(|(k, _)| k.eq_ignore_ascii_case("shortcuts"))
        .map(|(_, n)| n)
    else {
        unreachable!("shortcuts is a map")
    };
    let exists = entries.iter().any(|(_, n)| match n {
        Node::Map(entry) => matches!(field(entry, "Exe"), Some(Node::Str(e)) if same_exe(e, exe)),
        _ => false,
    });
    if exists {
        return Added::AlreadyPresent;
    }
    let next = entries
        .iter()
        .filter_map(|(k, _)| k.parse::<u64>().ok())
        .max()
        .map_or(0, |m| m + 1);
    let exe_q = quoted(exe.trim_matches('"'));
    let app_id = shortcut_app_id(&exe_q, name);
    let s = |v: &str| Node::Str(v.to_string());
    let entry = vec![
        ("appid".into(), Node::Int(app_id as i32)),
        ("AppName".into(), s(name)),
        ("Exe".into(), s(&exe_q)),
        ("StartDir".into(), s(&quoted(start_dir.trim_matches('"')))),
        ("icon".into(), s("")),
        ("ShortcutPath".into(), s("")),
        ("LaunchOptions".into(), s("")),
        ("IsHidden".into(), Node::Int(0)),
        ("AllowDesktopConfig".into(), Node::Int(1)),
        ("AllowOverlay".into(), Node::Int(1)),
        ("OpenVR".into(), Node::Int(0)),
        ("Devkit".into(), Node::Int(0)),
        ("DevkitGameID".into(), s("")),
        ("LastPlayTime".into(), Node::Int(0)),
        ("tags".into(), Node::Map(Vec::new())),
    ];
    entries.push((next.to_string(), Node::Map(entry)));
    Added::Added { app_id }
}

/// Adds a shortcut to the `shortcuts.vdf` at `path` (created when missing), writing through
/// a temporary file. A file that doesn't parse is left untouched.
pub fn add_to_file(path: &Path, name: &str, exe: &str, start_dir: &str) -> Result<Added> {
    let mut root = match fs::read(path) {
        Ok(bytes) => parse(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    let added = add_shortcut(&mut root, name, exe, start_dir);
    if matches!(added, Added::Added { .. }) {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("vdf.rimuru-tmp");
        fs::write(&tmp, serialize(&root))?;
        fs::rename(&tmp, path)?;
    }
    Ok(added)
}

/// Steam's install folder, from the registry on Windows and the usual places elsewhere.
pub fn find_steam() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam")
            && let Ok(path) = key.get_value::<String, _>("SteamPath")
            && Path::new(&path).join("userdata").is_dir()
        {
            return Ok(PathBuf::from(path));
        }
        Err(ShortcutError::SteamNotFound)
    }
    #[cfg(not(windows))]
    {
        let home = std::env::var_os("HOME").map(PathBuf::from).ok_or(ShortcutError::SteamNotFound)?;
        find_steam_in(&home)
    }
}

#[cfg(not(windows))]
fn find_steam_in(home: &Path) -> Result<PathBuf> {
    let candidates = [
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join("Library/Application Support/Steam"),
    ];
    candidates
        .into_iter()
        .find(|p| p.join("userdata").is_dir())
        .ok_or(ShortcutError::SteamNotFound)
}

/// The numeric user folders under `userdata/` (not the shared `0`).
pub fn steam_users(steam: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut users: Vec<(String, PathBuf)> = fs::read_dir(steam.join("userdata"))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().to_string();
            (id.parse::<u64>().is_ok_and(|n| n != 0)).then(|| (id, e.path()))
        })
        .collect();
    users.sort();
    if users.is_empty() {
        return Err(ShortcutError::NoUsers);
    }
    Ok(users)
}

/// Whether Steam seems to be running now; a best-effort guess that only adds a warning.
pub fn steam_running() -> bool {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey("Software\\Valve\\Steam\\ActiveProcess")
            .and_then(|k| k.get_value::<u32, _>("pid"))
            .is_ok_and(|pid| pid != 0)
    }
    #[cfg(target_os = "linux")]
    {
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return false;
        };
        fs::read_to_string(home.join(".steam/steam.pid"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .is_some_and(|pid| Path::new(&format!("/proc/{pid}")).exists())
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn existing() -> Vec<u8> {
        let mut root = vec![(
            "shortcuts".to_string(),
            Node::Map(vec![(
                "0".to_string(),
                Node::Map(vec![
                    ("appid".into(), Node::Int(-5)),
                    ("AppName".into(), Node::Str("Old Game".into())),
                    ("Exe".into(), Node::Str("\"C:\\Old\\old.exe\"".into())),
                    ("LastPlayTime".into(), Node::Long(7)),
                    ("tags".into(), Node::Map(vec![("0".into(), Node::Str("fav".into()))])),
                ]),
            )]),
        )];
        let _ = &mut root;
        serialize(&root)
    }

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn app_id_has_the_high_bit_set() {
        assert!(shortcut_app_id("\"a.exe\"", "A") & 0x8000_0000 != 0);
    }

    #[test]
    fn round_trips_existing_entries_byte_for_byte() {
        let bytes = existing();
        assert_eq!(serialize(&parse(&bytes).unwrap()), bytes);
    }

    #[test]
    fn adding_keeps_existing_entries_and_uses_the_next_index() {
        let mut root = parse(&existing()).unwrap();
        let before = root.clone();
        let added = add_shortcut(&mut root, "New", "C:\\New\\new.exe", "C:\\New");
        assert!(matches!(added, Added::Added { .. }));
        let Node::Map(entries) = &root[0].1 else { panic!() };
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0], match &before[0].1 { Node::Map(m) => m[0].clone(), _ => panic!() });
        assert_eq!(entries[1].0, "1");
        let Node::Map(e) = &entries[1].1 else { panic!() };
        assert_eq!(field(e, "Exe"), Some(&Node::Str("\"C:\\New\\new.exe\"".into())));
        assert_eq!(field(e, "StartDir"), Some(&Node::Str("\"C:\\New\"".into())));
        // And the result still parses back to the same tree.
        assert_eq!(parse(&serialize(&root)).unwrap(), root);
    }

    #[test]
    fn the_same_exe_is_not_added_twice() {
        let mut root = parse(&existing()).unwrap();
        assert_eq!(
            add_shortcut(&mut root, "Old again", "c:\\old\\OLD.exe", "C:\\Old"),
            Added::AlreadyPresent
        );
        let mut root2 = Vec::new();
        assert!(matches!(add_shortcut(&mut root2, "G", "g.exe", "."), Added::Added { .. }));
        assert_eq!(add_shortcut(&mut root2, "G", "\"g.exe\"", "."), Added::AlreadyPresent);
    }

    #[test]
    fn files_are_created_updated_and_bad_ones_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config/shortcuts.vdf");
        assert!(matches!(add_to_file(&path, "A", "a.exe", "."), Ok(Added::Added { .. })));
        assert!(matches!(add_to_file(&path, "B", "b.exe", "."), Ok(Added::Added { .. })));
        assert!(matches!(add_to_file(&path, "A", "a.exe", "."), Ok(Added::AlreadyPresent)));
        let Node::Map(entries) = &parse(&fs::read(&path).unwrap()).unwrap()[0].1.clone() else {
            panic!()
        };
        assert_eq!(entries.len(), 2);

        let bad = dir.path().join("bad.vdf");
        fs::write(&bad, [1u8, b'x']).unwrap();
        assert!(matches!(add_to_file(&bad, "A", "a.exe", "."), Err(ShortcutError::Parse(_))));
        assert_eq!(fs::read(&bad).unwrap(), [1u8, b'x']);
    }

    #[test]
    fn users_are_the_numeric_folders_except_zero() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(steam_users(dir.path()), Err(_)));
        for d in ["0", "123", "abc", "456"] {
            fs::create_dir_all(dir.path().join("userdata").join(d)).unwrap();
        }
        let ids: Vec<String> = steam_users(dir.path()).unwrap().into_iter().map(|u| u.0).collect();
        assert_eq!(ids, ["123", "456"]);
    }

    #[cfg(not(windows))]
    #[test]
    fn finds_steam_under_home() {
        let home = tempfile::tempdir().unwrap();
        assert!(matches!(find_steam_in(home.path()), Err(ShortcutError::SteamNotFound)));
        fs::create_dir_all(home.path().join(".local/share/Steam/userdata")).unwrap();
        assert_eq!(find_steam_in(home.path()).unwrap(), home.path().join(".local/share/Steam"));
    }
}
