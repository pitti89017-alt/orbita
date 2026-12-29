//! Quali programmi sono aperti.

use objc2_app_kit::NSWorkspace;
use orbita_platform::Aperta;

/// Le app aperte in questo momento, anche quelle senza finestre. Si può chiedere da qualunque thread.
pub fn aperte() -> Vec<Aperta> {
    let una = |a: &objc2_app_kit::NSRunningApplication| Aperta {
        nome: a.localizedName().map(|n| n.to_string()).unwrap_or_default(),
        chi: a.bundleIdentifier().map(|n| n.to_string()).unwrap_or_default(),
    };
    NSWorkspace::sharedWorkspace().runningApplications().iter().map(|a| una(&a)).collect()
}
