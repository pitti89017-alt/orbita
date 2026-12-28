fn main() {
    // Elenco chiuso: l'interfaccia può chiamare solo questi comandi, e solo se la finestra ne ha il permesso.
    let comandi = tauri_build::AppManifest::new().commands(&["pronta", "mappa_pronta", "computer", "consumi", "scansiona", "pausa", "annulla", "riposa", "tieni"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(comandi)).expect("configurazione di Tauri non valida");
}
