fn main() {
    // Elenco chiuso: l'interfaccia può chiamare solo questi comandi, e solo se la finestra ne ha il permesso.
    let comandi = tauri_build::AppManifest::new().commands(&[
        "pronta",
        "situazione",
        "analizza_disco",
        "ramo",
        "via",
        "pausa",
        "annulla",
        "computer",
        "consumi",
        "scansiona",
        "riposa",
        "tieni",
        "pulizia",
        "eliminabile",
        "anteprima",
        "grandi",
        "esegui",
        "rimetti",
        "elimina",
        "registro",
        "apri_cestino",
        "aggiornamenti",
        "aggiorna_da_sola",
        "cerca_aggiornamenti",
        "aggiorna_adesso",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(comandi)).expect("configurazione di Tauri non valida");
}
