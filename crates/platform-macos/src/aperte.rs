//! Quali programmi sono aperti, e quali ci sono.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::NSString;
use orbita_platform::Aperta;

/// Le app aperte in questo momento, anche quelle senza finestre. Si può chiedere da qualunque thread.
pub fn aperte() -> Vec<Aperta> {
    let una = |a: &objc2_app_kit::NSRunningApplication| Aperta {
        nome: a.localizedName().map(|n| n.to_string()).unwrap_or_default(),
        chi: a.bundleIdentifier().map(|n| n.to_string()).unwrap_or_default(),
    };
    NSWorkspace::sharedWorkspace().runningApplications().iter().map(|a| una(&a)).collect()
}

/// C'è un'app con questo nome interno, in qualunque cartella sia? Lo dice macOS, che tiene l'elenco di tutte.
pub fn installata(chi: &str) -> bool {
    NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&NSString::from_str(chi)).is_some()
}
