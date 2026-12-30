//! Cosa si apre per disinstallare un'app: lei, i suoi posti, e nient'altro. Tutto in cartelle di prova.
// Gli stessi percorsi e collegamenti del Mac: su Windows si disinstalla in un altro modo.
#![cfg(unix)]

mod comune;

use comune::{Banco, CestinoDiProva, MB, ora};
use orbita_core::{
    Controllo, IdNodo,
    app::{Cosa, DaTogliere, Installata, altre_copie, anteprima, disinstallatore, pesa},
    lettore_del_sistema,
    pulizia::{Divieto, Esito, Motivo, NientePiano, Piano, Protetti, Registro, Riepilogo, Salto, Sistema, Stato, esegui, rimetti},
};
use orbita_platform::Rifiuto;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

const ID: &str = "com.ditta.prova";

/// Un computer con la cartella delle app, un'app e tutto quello che lascia in giro.
struct Computer {
    b: Banco,
    app: PathBuf,
    cartelle: Vec<PathBuf>,
    protetti: Protetti,
}

fn scrivi(via: &Path) {
    fs::create_dir_all(via.parent().unwrap()).unwrap();
    fs::write(via, vec![7; 1000]).unwrap();
}

/// I posti in cui l'app di prova lascia qualcosa, dentro la cartella personale.
const SUOI: &[(&str, Cosa)] = &[
    ("Library/Application Support/com.ditta.prova", Cosa::Dati),
    ("Library/Caches/com.ditta.prova", Cosa::Cache),
    ("Library/Preferences/com.ditta.prova.plist", Cosa::Impostazioni),
    ("Library/Containers/com.ditta.prova", Cosa::Contenitore),
    ("Library/Saved Application State/com.ditta.prova.savedState", Cosa::Finestre),
    ("Library/HTTPStorages/com.ditta.prova", Cosa::Web),
    ("Library/WebKit/com.ditta.prova", Cosa::Web),
    ("Library/Logs/com.ditta.prova", Cosa::Registri),
];

/// Cose che le assomigliano, o che stanno lì accanto.
const DI_ALTRI: &[&str] = &[
    "Library/Application Support/com.ditta.prova.aiuto",
    "Library/Application Support/com.ditta.altra",
    "Library/Application Support/Prova",
    "Library/Caches/com.ditta.prov",
    "Library/Group Containers/ABCDE12345.com.ditta.prova",
    "Library/Preferences/com.ditta.prova.plist.bak",
    "Library/Keychains/login.keychain-db",
    "Documents/com.ditta.prova",
];

fn computer() -> Computer {
    let b = Banco::nuovo(Sistema::Macos);
    let sistema = b.radice.join("Applications");
    let mie = b.posti.personale.join("Applications");
    fs::create_dir_all(&mie).unwrap();
    let app = sistema.join("Prova.app");
    scrivi(&app.join("Contents/Info.plist"));
    scrivi(&sistema.join("Altra.app/Contents/Info.plist"));
    let casa = &b.posti.personale;
    for (p, _) in SUOI {
        if p.ends_with(".plist") { scrivi(&casa.join(p)) } else { scrivi(&casa.join(p).join("dentro")) }
    }
    for p in DI_ALTRI {
        scrivi(&casa.join(p));
    }
    let protetti = Protetti::con(&b.posti, std::slice::from_ref(&sistema));
    Computer { app, cartelle: vec![sistema, mie], protetti, b }
}

impl Computer {
    fn casa(&self) -> &Path {
        &self.b.posti.personale
    }

    fn scelta(&self, app: &Path, id: &str) -> Option<DaTogliere> {
        DaTogliere::nuova(self.casa(), app, id, &self.cartelle, &[], &[])
    }
}

#[test]
fn si_apre_solo_quello_dell_app_scelta() {
    let c = computer();
    let d = c.scelta(&c.app, ID).unwrap();
    let trovati: Vec<_> = d.residui().iter().map(|(via, cosa)| (via.strip_prefix(c.casa()).unwrap().to_str().unwrap(), *cosa)).collect();
    assert_eq!(trovati, SUOI);
    assert!(c.protetti.permette_app(&c.app, &d).is_ok());
    for (via, _) in d.residui() {
        assert!(c.protetti.permette_app(via, &d).is_ok(), "{via:?}");
        // Senza disinstallare, resta tutto chiuso com'era.
        assert!(c.protetti.permette(via, Motivo::Scelta).is_err(), "{via:?}");
    }
    let chiusi = DI_ALTRI.iter().map(|p| c.casa().join(p));
    let chiusi = chiusi.chain(["", "Library", "Library/Application Support", "Library/Caches", "Library/Preferences", "Library/Containers", "Applications"].map(|p| c.casa().join(p)));
    let chiusi = chiusi.chain([c.cartelle[0].clone(), c.cartelle[0].join("Altra.app"), c.app.join("Contents"), c.b.radice.clone()]);
    for via in chiusi {
        assert_eq!(c.protetti.permette_app(&via, &d), Err(Divieto::NonPermesso), "{via:?}");
    }
}

#[test]
fn quello_che_si_propone_non_comprende_dati_e_impostazioni() {
    let proposti: Vec<_> = [Cosa::App, Cosa::Cache, Cosa::Registri, Cosa::Finestre, Cosa::Dati, Cosa::Impostazioni, Cosa::Contenitore, Cosa::Web, Cosa::Avvio].into_iter().filter(|c| c.proposto()).collect();
    assert_eq!(proposti, [Cosa::App, Cosa::Cache, Cosa::Registri, Cosa::Finestre]);
}

#[test]
fn un_nome_interno_strano_non_apre_niente() {
    let c = computer();
    let strani = ["", "a.b", "a..c.d", ".a.b.c", "a.b.c.", "a.b.c/..", "../x.y.z", "a.b.*", "a.b.c d", "com.apple.mail", "COM.Apple.x.y", "com.orbita.desktop", "Com.Orbita.altro", "a.b.é"];
    for id in strani {
        // Anche se una cartella con quel nome c'è davvero.
        let _ = fs::create_dir_all(c.casa().join("Library/Caches").join(id));
        let d = c.scelta(&c.app, id).unwrap();
        assert!(d.residui().is_empty(), "{id:?}: {:?}", d.residui());
    }
    let lungo = format!("a.b.{}", "c".repeat(300));
    assert!(c.scelta(&c.app, &lungo).unwrap().residui().is_empty());
}

#[test]
fn due_app_con_lo_stesso_nome_interno_niente_residui() {
    let c = computer();
    let copia = c.b.radice.join("Users/io/Downloads/Prova.app");
    let d = DaTogliere::nuova(c.casa(), &c.app, ID, &c.cartelle, std::slice::from_ref(&copia), &[]).unwrap();
    assert!(d.residui().is_empty());
    assert!(c.protetti.permette_app(&c.app, &d).is_ok());
    // Sé stessa, scritta con altre maiuscole, non è un'altra copia.
    let lei = [c.cartelle[0].join("PROVA.app")];
    assert!(!DaTogliere::nuova(c.casa(), &c.app, ID, &c.cartelle, &lei, &[]).unwrap().residui().is_empty());
}

#[test]
fn fuori_dalle_cartelle_delle_app_non_si_tocca() {
    let c = computer();
    for via in [c.casa().join("Documents/Falsa.app"), c.cartelle[0].join("a/b/Fondo.app"), c.cartelle[0].join("Prova"), c.cartelle[0].clone(), PathBuf::from("Prova.app")] {
        assert!(c.scelta(&via, ID).is_none(), "{via:?}");
    }
    // In una sottocartella di un livello, e tra le proprie, sì.
    for via in [c.cartelle[0].join("Ditta/Due.app"), c.cartelle[1].join("Tre.app")] {
        scrivi(&via.join("Contents/Info.plist"));
        assert!(c.protetti.permette_app(&via, &c.scelta(&via, "com.ditta.due").unwrap()).is_ok(), "{via:?}");
    }
}

#[test]
fn un_collegamento_non_si_segue() {
    let c = computer();
    let cache = c.casa().join("Library/Caches").join(ID);
    fs::remove_dir_all(&cache).unwrap();
    std::os::unix::fs::symlink(c.casa().join("Documents"), &cache).unwrap();
    let d = c.scelta(&c.app, ID).unwrap();
    assert!(!d.residui().iter().any(|(via, _)| *via == cache), "non si propone nemmeno");
    assert_eq!(c.protetti.permette_app(&cache, &d), Err(Divieto::NonPermesso));

    // Cambiato dopo che lo si è guardato: la cartella che li contiene porta altrove.
    let sopra = c.casa().join("Library/Logs");
    fs::rename(&sopra, c.casa().join("altrove")).unwrap();
    std::os::unix::fs::symlink(c.casa().join("altrove"), &sopra).unwrap();
    assert_eq!(c.protetti.permette_app(&sopra.join(ID), &d), Err(Divieto::Link));

    // L'app stessa diventata un collegamento.
    fs::rename(&c.app, c.casa().join("spostata.app")).unwrap();
    std::os::unix::fs::symlink(c.casa().join("spostata.app"), &c.app).unwrap();
    assert_eq!(c.protetti.permette_app(&c.app, &d), Err(Divieto::Link));
}

#[test]
fn le_voci_di_avvio_dell_app_si_riconoscono() {
    let c = computer();
    let agenti = c.casa().join("Library/LaunchAgents");
    let (sua, altrui, fuori) = (agenti.join("com.ditta.aiuto.plist"), agenti.join("com.ditta.x.plist"), c.b.radice.join("Library/LaunchAgents/com.ditta.y.plist"));
    for via in [&sua, &altrui, &fuori] {
        scrivi(via);
    }
    let dentro = c.app.join("Contents/MacOS/aiuto");
    let voci = [(sua.clone(), dentro.clone()), (altrui.clone(), PathBuf::from("/usr/local/bin/x")), (fuori.clone(), dentro.clone())];
    let d = DaTogliere::nuova(c.casa(), &c.app, ID, &c.cartelle, &[], &voci).unwrap();
    assert!(d.residui().contains(&(sua.clone(), Cosa::Avvio)));
    assert!(c.protetti.permette_app(&sua, &d).is_ok());
    for via in [altrui, fuori] {
        assert_eq!(c.protetti.permette_app(&via, &d), Err(Divieto::NonPermesso), "{via:?}");
    }
    // Un programma che ha solo un nome simile non è suo.
    let simile = [(sua.clone(), PathBuf::from(format!("{}2/Contents/MacOS/aiuto", c.app.display())))];
    let d = DaTogliere::nuova(c.casa(), &c.app, ID, &c.cartelle, &[], &simile).unwrap();
    assert_eq!(c.protetti.permette_app(&sua, &d), Err(Divieto::NonPermesso));
}

/// Il computer di prova con il suo Cestino e il suo registro, fuori da tutto il resto.
struct Prova {
    c: Computer,
    d: Arc<DaTogliere>,
    fuori: tempfile::TempDir,
    cestino: CestinoDiProva,
    registro: Registro,
}

fn prova() -> Prova {
    let c = computer();
    let d = Arc::new(c.scelta(&c.app, ID).unwrap());
    let fuori = tempfile::tempdir_in(c.b.radice.parent().unwrap()).unwrap();
    let dove = fuori.path().canonicalize().unwrap();
    Prova { c, d, cestino: CestinoDiProva::nuovo(dove.join("Cestino")), registro: Registro::apri(&dove.join("registro.db")).unwrap(), fuori }
}

impl Prova {
    fn piano(&self, scelti: &[usize], aperte: &[(&str, &str)]) -> Piano {
        anteprima(&self.d, scelti, &self.c.protetti, &ora(aperte), &Controllo::default()).unwrap()
    }

    fn tutto(&self) -> Vec<usize> {
        (0..self.d.residui().len()).collect()
    }

    fn esegui(&mut self, piano: Piano, aperte: &'static [(&'static str, &'static str)]) -> Riepilogo {
        esegui(piano, &self.cestino, &mut self.registro, &self.c.protetti, &|| ora(aperte), &Controllo::default(), &|_| ())
    }

    /// L'app e tutto quello che lascia sono ancora dov'erano.
    fn tutto_a_posto(&self) -> bool {
        self.c.app.join("Contents/Info.plist").exists() && self.d.residui().iter().all(|(v, _)| v.exists())
    }
}

fn saltate(piano: &Piano) -> Vec<Option<Salto>> {
    piano.voci.iter().map(|v| v.salto.clone()).collect()
}

#[test]
fn l_anteprima_mette_l_app_per_prima_e_solo_quello_che_si_sceglie() {
    let p = prova();
    let piano = p.piano(&[1, 1], &[]);
    assert_eq!(piano.voci.iter().map(|v| (v.nodo, v.via.clone())).collect::<Vec<_>>(), [(IdNodo(0), p.c.app.clone()), (IdNodo(2), p.d.residui()[1].0.clone())]);
    assert!(piano.voci.iter().all(|v| v.salto.is_none() && v.peso > 0));
    assert!(p.tutto_a_posto(), "l'anteprima non tocca niente");
    let no = anteprima(&p.d, &[99], &p.c.protetti, &ora(&[]), &Controllo::default());
    assert_eq!(no.err(), Some(NientePiano::NumeroInventato));
}

#[test]
fn se_l_app_non_si_sposta_i_residui_restano() {
    let mut p = prova();
    p.cestino.rifiuta = |v| v.to_string_lossy().ends_with(".app").then_some(Rifiuto::SenzaPermesso);
    let piano = p.piano(&p.tutto(), &[]);
    let r = p.esegui(piano, &[]);
    assert_eq!(r.voci[0].esito, Esito::Saltato(Salto::SenzaPermesso));
    assert!(r.voci[1..].iter().all(|v| v.esito == Esito::Saltato(Salto::AppRimasta)), "{:?}", r.voci);
    assert!(p.tutto_a_posto());
    assert!(p.cestino.dentro().is_empty());
}

#[test]
fn con_l_app_aperta_non_si_tocca_niente() {
    const APERTA: &[(&str, &str)] = &[("Prova", "com.ditta.prova")];
    let mut p = prova();
    let aperta = Some(Salto::AppAperta("Prova".into()));
    // Lei, un suo aiutante, o un programma che si chiama come lei quando di lei non si sa il nome interno.
    for aperte in [APERTA, &[("Aiuto", "com.ditta.prova.aiuto")]] {
        let piano = p.piano(&p.tutto(), aperte);
        assert!(matches!(saltate(&piano)[0], Some(Salto::AppAperta(_))), "{aperte:?}");
        assert!(saltate(&piano)[1..].iter().all(|s| *s == Some(Salto::AppRimasta)));
    }
    assert!(p.piano(&[], &[("Altro", "com.ditta.provatore")]).voci[0].salto.is_none());
    let senza_nome = Arc::new(p.c.scelta(&p.c.app, "").unwrap());
    let piano = anteprima(&senza_nome, &[], &p.c.protetti, &ora(&[("Prova", "")]), &Controllo::default()).unwrap();
    assert_eq!(saltate(&piano), [Some(Salto::AppAperta("Prova".into()))]);
    // Aperta dopo l'anteprima.
    let piano = p.piano(&p.tutto(), &[]);
    let r = p.esegui(piano, APERTA);
    assert_eq!(Some(r.voci[0].esito.clone()), aperta.clone().map(Esito::Saltato));
    assert!(p.tutto_a_posto() && p.cestino.dentro().is_empty());
    // Se il sistema non dice cosa è aperto, non si indovina.
    let muto = anteprima(&p.d, &[], &p.c.protetti, &orbita_core::pulizia::Adesso { aperte: None, ..ora(&[]) }, &Controllo::default()).unwrap();
    assert_eq!(saltate(&muto), [Some(Salto::InUso)]);
}

#[test]
fn quello_che_ho_tolto_si_rimette_a_posto() {
    let mut p = prova();
    let piano = p.piano(&p.tutto(), &[]);
    // Una cache cambia mentre si guarda l'anteprima: è sempre lei.
    scrivi(&p.d.residui()[1].0.join("nuovo"));
    let r = p.esegui(piano, &[]);
    assert!(r.voci.iter().all(|v| v.esito == Esito::NelCestino), "{:?}", r.voci);
    assert!(!p.c.app.exists() && p.d.residui().iter().all(|(v, _)| !v.exists()));
    let voci = p.registro.operazioni().unwrap().remove(0).voci;
    assert!(voci.iter().all(|v| v.regola.as_deref() == Some("app:Prova") && v.stato == Stato::NelCestino));
    let tornate = rimetti(r.operazione.unwrap(), &p.cestino, &mut p.registro, &Controllo::default(), 1, &|_| ()).unwrap();
    assert_eq!(tornate.len(), voci.len());
    assert!(p.tutto_a_posto(), "{tornate:?}");
    let _ = &p.fuori;
}

#[test]
fn il_peso_conta_app_e_residui_una_volta_sola() {
    let c = computer();
    let voce = c.casa().join("Library/LaunchAgents/com.ditta.aiuto.plist");
    scrivi(&voce);
    let dentro = c.app.join("Contents/MacOS/aiuto");
    // La stessa voce detta due volte non si conta due volte.
    let voci = [(voce.clone(), dentro.clone()), (voce.clone(), dentro)];
    let d = DaTogliere::nuova(c.casa(), &c.app, ID, &c.cartelle, &[], &voci).unwrap();
    assert_eq!(d.residui().len(), SUOI.len() + 1);
    // Un megabyte in ognuno dei suoi dieci posti, e tanto di più accanto.
    for (via, _) in d.residui() {
        let file = if via.is_dir() { via.join("dentro") } else { via.clone() };
        fs::write(file, vec![7; MB as usize]).unwrap();
    }
    fs::write(c.app.join("Contents/Info.plist"), vec![7; MB as usize]).unwrap();
    for via in DI_ALTRI {
        fs::write(c.casa().join(via), vec![7; 8 * MB as usize]).unwrap();
    }
    let peso = pesa(&d, lettore_del_sistema(), &Controllo::default()).unwrap();
    assert!(peso.byte >= 10 * MB && peso.byte < 11 * MB, "{peso:?}");
    assert!(!peso.parziale);
}

#[test]
fn si_puo_annullare_mentre_misura() {
    let c = computer();
    let controllo = Controllo::default();
    controllo.annulla();
    assert_eq!(pesa(&c.scelta(&c.app, ID).unwrap(), lettore_del_sistema(), &controllo), None);
}

/// Se una cartella non si apre, il peso si dice «almeno».
#[test]
fn quello_che_non_si_legge_si_dice() {
    use std::os::unix::fs::PermissionsExt;
    let c = computer();
    let chiusa = c.casa().join("Library/Containers").join(ID);
    let d = c.scelta(&c.app, ID).unwrap();
    fs::set_permissions(&chiusa, fs::Permissions::from_mode(0o000)).unwrap();
    // Chi prova da amministratore legge lo stesso: allora non c'è niente da vedere.
    let si_legge = fs::read_dir(&chiusa).is_ok();
    let peso = pesa(&d, lettore_del_sistema(), &Controllo::default()).unwrap();
    fs::set_permissions(&chiusa, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(peso.parziale, !si_legge, "{peso:?}");
}

#[test]
fn le_altre_copie_sono_quelle_fuori_dal_cestino() {
    let app = |via: &str, id: &str| Installata { via: via.into(), id: id.into(), ..Default::default() };
    let lei = "/Applications/Prova.app";
    let tutte = [app(lei, ID), app("/Users/io/Applications/Prova vecchia.app", "COM.DITTA.PROVA"), app("/Applications/Altra.app", "com.ditta.altra")];
    let note = ["/Applications/PROVA.app", "/Users/io/.Trash/Prova.app", "/Volumes/Disco/.Trashes/501/Prova.app", "/private/var/folders/x/AppTranslocation/y/d/Prova.app", "/Users/io/Downloads/Prova.app", "/Users/io/Applications/Prova vecchia.app"].map(PathBuf::from);
    assert_eq!(altre_copie(Path::new(lei), ID, &tutte, &note), ["/Users/io/Applications/Prova vecchia.app", "/Users/io/Downloads/Prova.app"].map(PathBuf::from));
    // Senza nome interno non si sa chi è copia di chi.
    assert!(altre_copie(Path::new(lei), "", &tutte, &note).is_empty());
}

#[test]
fn il_programma_di_rimozione_si_trova_dentro_o_accanto() {
    let c = computer();
    let sistema = &c.cartelle[0];
    let finto = |via: &Path| scrivi(&via.join("Contents/Info.plist"));
    assert_eq!(disinstallatore(&c.app, &c.cartelle), None);
    // Quello di un altro, nella cartella di tutte le app, non è il suo.
    finto(&sistema.join("Uninstall Altra.app"));
    assert_eq!(disinstallatore(&c.app, &c.cartelle), None);
    let accanto = sistema.join("Disinstalla Prova.app");
    finto(&accanto);
    assert_eq!(disinstallatore(&c.app, &c.cartelle), Some(accanto.clone()));
    // Quello dentro l'app è il più sicuro: vince.
    let dentro = c.app.join("Contents/Resources/Uninstall.app");
    finto(&dentro);
    assert_eq!(disinstallatore(&c.app, &c.cartelle), Some(dentro));
    // In una cartella tutta sua basta che si chiami «Uninstaller».
    let (due, suo) = (sistema.join("Ditta/Due.app"), sistema.join("Ditta/Uninstaller.app"));
    finto(&due);
    finto(&suo);
    assert_eq!(disinstallatore(&due, &c.cartelle), Some(suo));
    // Lui non è il programma di rimozione di sé stesso.
    assert_eq!(disinstallatore(&accanto, &c.cartelle), None);
}

#[test]
fn una_cartella_rimasta_si_apre_solo_in_programs() {
    let b = Banco::nuovo(Sistema::Windows);
    let programmi = b.posti.locale.as_ref().unwrap().join("Programs");
    let (sua, altra, fondo, fuori) = (programmi.join("Ditta.App 2"), programmi.join("Altra"), programmi.join("Altra/sotto"), b.posti.locale.as_ref().unwrap().join("Ditta"));
    for via in [&sua, &fondo, &fuori] {
        scrivi(&via.join("dentro"));
    }
    let protetti = Protetti::con(&b.posti, &[]);
    let d = DaTogliere::rimasta(&programmi, &sua).unwrap();
    assert_eq!((d.nome().as_str(), d.residui().len()), ("Ditta.App 2", 0));
    assert!(protetti.permette_app(&sua, &d).is_ok());
    assert!(protetti.permette(&sua, Motivo::Scelta).is_err(), "senza disinstallare resta chiusa");
    for via in [&altra, &fuori, &programmi] {
        assert_eq!(protetti.permette_app(via, &d), Err(Divieto::NonPermesso), "{via:?}");
    }
    for no in [&fondo, &fuori, &programmi, &programmi.join("non c'è"), &sua.join("dentro")] {
        assert!(DaTogliere::rimasta(&programmi, no).is_none(), "{no:?}");
    }
    // Un collegamento non si segue.
    let finta = programmi.join("Finta");
    std::os::unix::fs::symlink(&fuori, &finta).unwrap();
    assert!(DaTogliere::rimasta(&programmi, &finta).is_none());

    // Dentro può essere rimasto qualcosa di chi la usava: allora non si sposta.
    let d = Arc::new(d);
    let prova = || anteprima(&d, &[], &protetti, &ora(&[]), &Controllo::default()).unwrap().voci.remove(0).salto;
    assert_eq!(prova(), None);
    scrivi(&sua.join("dati/.ssh/id_ed25519"));
    assert!(matches!(prova(), Some(Salto::Vietato(_))), "{:?}", prova());
}

#[test]
fn dopo_il_programma_di_rimozione_si_tolgono_i_residui() {
    let mut p = prova();
    // Finché l'app c'è, non si può fare come se non ci fosse.
    assert!(p.d.senza_app(&[]).is_none());
    fs::remove_dir_all(&p.c.app).unwrap();
    // Il programma di rimozione si è già portato via la cache.
    fs::remove_dir_all(&p.d.residui()[1].0).unwrap();
    // Con un'altra copia in giro i file servono a lei.
    assert!(p.d.senza_app(&[p.c.b.radice.join("Users/io/Prova.app")]).is_none());
    let d = Arc::new(p.d.senza_app(&[]).unwrap());
    let tutti: Vec<usize> = (0..d.residui().len()).collect();
    let chiedi = || anteprima(&d, &tutti, &p.c.protetti, &ora(&[]), &Controllo::default()).unwrap();
    let piano = chiedi();
    assert_eq!(piano.voci.iter().map(|v| v.via.clone()).collect::<Vec<_>>(), d.residui().iter().map(|(v, _)| v.clone()).collect::<Vec<_>>());
    assert!(saltate(&piano).iter().enumerate().all(|(i, s)| if i == 1 { s.is_some() } else { s.is_none() }), "{:?}", saltate(&piano));

    // Rimessa nel frattempo: quello che ha lasciato le serve ancora.
    scrivi(&p.c.app.join("Contents/Info.plist"));
    assert!(saltate(&chiedi()).iter().all(|s| *s == Some(Salto::AppRimasta)));
    fs::remove_dir_all(&p.c.app).unwrap();

    // La prima che non si sposta non ferma le altre: non è l'app.
    p.cestino.rifiuta = |v| v.to_string_lossy().contains("Application Support").then_some(Rifiuto::SenzaPermesso);
    let r = p.esegui(piano, &[]);
    assert_eq!(r.voci[0].esito, Esito::Saltato(Salto::SenzaPermesso));
    assert_eq!(r.voci.iter().filter(|v| v.esito == Esito::NelCestino).count(), d.residui().len() - 2, "{:?}", r.voci);
}

#[test]
fn un_app_tornata_dopo_l_anteprima_si_tiene_le_sue_cose() {
    let mut p = prova();
    fs::remove_dir_all(&p.c.app).unwrap();
    let d = Arc::new(p.d.senza_app(&[]).unwrap());
    let piano = anteprima(&d, &[0, 1], &p.c.protetti, &ora(&[]), &Controllo::default()).unwrap();
    // Reinstallata mentre il foglio della conferma era aperto.
    scrivi(&p.c.app.join("Contents/Info.plist"));
    let r = p.esegui(piano, &[]);
    assert_eq!(r.voci.iter().map(|v| v.esito.clone()).collect::<Vec<_>>(), [Esito::Saltato(Salto::AppRimasta), Esito::Saltato(Salto::AppRimasta)]);
    assert!(d.residui().iter().all(|(v, _)| v.exists()));
}

#[test]
fn il_programma_di_rimozione_di_un_altra_app_non_si_propone() {
    let c = computer();
    let sistema = &c.cartelle[0];
    let finto = |via: PathBuf| scrivi(&via.join("Contents/Info.plist"));
    let trova = |app: &str| disinstallatore(&sistema.join(app), &c.cartelle);
    // In «Utility» e nelle cartelle condivise ci sono app che non c'entrano una con l'altra.
    for (cartella, di_un_altro) in [("Utilities", "Uninstall Bar.app"), ("Utilities", "Uninstaller.app"), ("Ditta", "Uninstall Bar.app")] {
        let (foo, altro) = (format!("{cartella}/Foo.app"), format!("{cartella}/{di_un_altro}"));
        finto(sistema.join(&foo));
        finto(sistema.join(&altro));
        assert_eq!(trova(&foo), None, "{altro}");
        fs::remove_dir_all(sistema.join(cartella)).unwrap();
    }
    // Un nome corto, o l'inizio di un altro, non è lo stesso nome.
    finto(sistema.join("Go.app"));
    finto(sistema.join("Uninstall Google Drive.app"));
    finto(sistema.join("Uninstall Prova Pro.app"));
    assert_eq!(trova("Go.app"), None);
    assert_eq!(trova("Prova.app"), None);
    // Il suo resta suo, comunque sia scritto.
    finto(sistema.join("ProvaUninstaller.app"));
    assert_eq!(trova("Prova.app"), Some(sistema.join("ProvaUninstaller.app")));
    // In una cartella con più app, «Uninstaller» da solo non dice di quale è; con il nome della cartella sì, se l'app è una.
    for via in ["Suite/Uno.app", "Suite/Due.app", "Suite/Uninstaller.app"] {
        finto(sistema.join(via));
    }
    assert_eq!(trova("Suite/Uno.app"), None);
    finto(sistema.join("Studio Tre/Tre.app"));
    finto(sistema.join("Studio Tre/Uninstall Studio Tre.app"));
    assert_eq!(trova("Studio Tre/Tre.app"), Some(sistema.join("Studio Tre/Uninstall Studio Tre.app")));
}

#[test]
fn la_cartella_dei_pezzi_condivisi_di_windows_non_e_di_nessuna_app() {
    let b = Banco::nuovo(Sistema::Windows);
    let programmi = b.posti.locale.as_ref().unwrap().join("Programs");
    scrivi(&programmi.join("Common/dentro"));
    assert!(DaTogliere::rimasta(&programmi, &programmi.join("Common")).is_none());
}
