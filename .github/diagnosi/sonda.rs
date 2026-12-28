//! Temporaneo: da un'app con identità propria, che errore danno i posti che macOS riserva a chi ha l'accesso completo?
use std::{fs, io, path::Path};
fn esito(r: io::Result<()>) -> String {
    match r { Ok(()) => "si apre".into(), Err(e) => format!("{:?} (codice {:?})", e.kind(), e.raw_os_error()) }
}
fn main() {
    let casa = std::env::var("HOME").unwrap();
    for p in ["~/Library/Application Support/com.apple.TCC", "~/Library/Application Support/com.apple.TCC/TCC.db", "/Library/Application Support/com.apple.TCC/TCC.db",
        "/Library/Preferences/com.apple.TimeMachine.plist", "~/Library/Safari", "~/Library/Safari/Bookmarks.plist", "~/Library/Mail", "~/Library/Messages", "~/Library/Cookies",
        "~/Library/HomeKit", "~/Library/Suggestions", "~/Library/IdentityServices", "~/Library/Metadata/CoreSpotlight", "~/Library/PersonalizationPortrait", "~/.Trash", "~/Library/Application Support/AddressBook", "~/Library/Calendars"] {
        let v = p.replace('~', &casa);
        let v = Path::new(&v);
        let c = if v.is_dir() { esito(fs::read_dir(v).map(|_| ())) } else { esito(fs::File::open(v).map(|_| ())) };
        println!("{p}: {c}; esiste secondo stat: {}", esito(fs::symlink_metadata(v).map(|_| ())));
    }
}
