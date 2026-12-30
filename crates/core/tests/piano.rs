//! L'anteprima: cosa succederebbe adesso. Non sposta, non elimina e non scarica niente.
mod comune;

use comune::{Banco, MB, Scena, TRA, impronta, ora, progetto};
use orbita_core::{
    Controllo, IdNodo, lettore_del_sistema,
    pulizia::{Adesso, Divieto, NientePiano, Piani, Piano, Salto, Sistema, VocePiano, prepara, si_puo_togliere},
};
use orbita_platform::{Lettore, Tipo, Voce};
use std::{fs, io, path::Path};

/// Il peso c'è tutto e niente resta occupato. Il disco può tenere qualche byte per sé.
fn torna_tutto(v: &VocePiano) {
    assert_eq!(v.salto, None);
    assert!(v.libera + v.trattenuti == v.peso && v.trattenuti < 64 << 10, "{v:?}");
}

#[test]
fn l_anteprima_non_cambia_niente() {
    let b = Banco::nuovo(Sistema::Macos);
    progetto(&b, "Progetti/sito");
    b.file("{cache}/Homebrew/x", 3 * MB);
    b.file("{temporanei}/grande.tmp", MB);
    b.file("Documents/tesi.docx", MB);
    let s = Scena::nuova(b);
    let guarda = || impronta(&s.b.radice);
    let prima = guarda();
    let p = s.piano(&["Progetti/sito/node_modules", "{cache}/Homebrew", "{temporanei}/grande.tmp", "Documents/tesi.docx"]);
    assert_eq!(p.voci.len(), 4);
    p.voci.iter().for_each(torna_tutto);
    assert_eq!(p.voci.iter().map(|v| v.peso >= MB).collect::<Vec<_>>(), [true; 4]);
    // Le prime tre le riconosce una regola, l'ultima l'ha scelta l'utente.
    assert_eq!(p.voci.iter().map(|v| v.regola.is_some()).collect::<Vec<_>>(), [true, true, true, false]);
    assert!(p.voci.iter().all(|v| v.identita.is_some()));
    assert!(prima.len() > 10 && prima == guarda());
}

#[test]
fn app_aperta_si_salta_col_suo_nome() {
    let b = Banco::nuovo(Sistema::Macos);
    for f in ["Google/Chrome/Default/Cache/x", "com.una.app/x", "com.una.app.aggiornamenti/x", "Spotify/x", "Acme/x", "com.altra/x", "Homebrew/x"] {
        b.file(&format!("{{cache}}/{f}"), MB);
    }
    let s = Scena::nuova(b);
    let tutte = ["{cache}/Google/Chrome/Default/Cache", "{cache}/com.una.app", "{cache}/com.una.app.aggiornamenti", "{cache}/Spotify", "{cache}/Acme", "{cache}/com.altra", "{cache}/Homebrew"];
    let salti = |aperte: &Adesso| s.con(&tutte, aperte).voci.into_iter().map(|v| v.salto).collect::<Vec<_>>();
    let di = |nome: &str| Some(Salto::AppAperta(nome.into()));

    assert_eq!(salti(&ora(&[])), [const { None }; 7]);
    let aperte = ora(&[("Google Chrome", "com.google.Chrome"), ("Una", "com.una.app"), ("Spotify", "com.spotify.client"), ("Editor", "com.acme.editor")]);
    assert_eq!(salti(&aperte), [di("Google Chrome"), di("Una"), di("Una"), di("Spotify"), di("Editor"), None, None]);
    // Se il sistema non dice quali app sono aperte, si tocca solo quello che non dipende da un'app.
    let salti = salti(&Adesso { aperte: None, ..ora(&[]) });
    assert!(salti[..6].iter().all(|s| *s == Some(Salto::InUso)) && salti[6].is_none(), "{salti:?}");
    // Una voce saltata non promette spazio, ma dice quanto pesa.
    let v = &s.con(&tutte[..1], &aperte).voci[0];
    assert!((v.libera, v.trattenuti) == (0, 0) && v.peso >= MB);
}

#[test]
fn file_sincronizzato_si_rifiuta() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Dropbox/film.mov", MB);
    b.file("Documents/film.mov", MB);
    b.file("Documents/viaggio/film.mov", MB);
    let s = Scena::nuova(b);
    assert_eq!(s.salto("Dropbox/film.mov"), Some(Salto::Vietato(Divieto::Sincronizzato)));
    assert_eq!(s.salto("Documents/film.mov"), None);
    // Una cartella sua si può scegliere intera, quelle di ogni utente no.
    assert_eq!(s.salto("Documents/viaggio"), None);
    assert!(matches!(s.salto("Documents"), Some(Salto::Vietato(_))));
}

/// Una cartella scelta a mano si porta dietro tutto: quello che da solo non si potrebbe toccare non deve andarsene con lei.
#[test]
fn una_cartella_scelta_a_mano_si_guarda_anche_dentro() {
    let sincronizzato = Some(Salto::Vietato(Divieto::Sincronizzato));
    let protetto = Some(Salto::Vietato(Divieto::ContieneProtetti));
    let casi = [
        ("foto/2024/mare.jpg", None),
        // La storia di un progetto va via con il progetto, e così le cose nascoste e i programmi che ha compilato.
        ("sito/.git/objects/x", None),
        ("sito/.env", None),
        ("sito/dist/Sito.app/Contents/x", None),
        ("video/Mare.imovielibrary/x", None),
        // Un pezzo di codice che si chiama come un programma non è la sua cartella.
        ("sito/node_modules/dropbox/x", None),
        ("sotto/.stfolder/x", sincronizzato.clone()),
        ("sotto/._sync_1a2b.db", sincronizzato.clone()),
        ("sotto/Dropbox/x", sincronizzato.clone()),
        ("sotto/OneDrive - Ditta/x", sincronizzato.clone()),
        ("sotto/vecchio mac/.ssh/id", protetto.clone()),
        ("sotto/vecchio mac/.gnupg/x", protetto.clone()),
        ("sotto/Foto.photoslibrary/x", protetto.clone()),
        ("sotto/Mac.sparsebundle/x", protetto.clone()),
    ];
    for (f, atteso) in casi {
        let b = Banco::nuovo(Sistema::Macos);
        b.file(&format!("Lavoro/roba/{f}"), MB);
        b.file("Lavoro/roba/altro", MB);
        let s = Scena::nuova(b);
        assert_eq!(s.salto("Lavoro/roba"), atteso, "{f}");
        assert_eq!(s.salto("Lavoro"), atteso, "{f}, un livello più su");
    }
}

/// Quello che la finestra chiede mentre si gira per le cartelle: risponde subito, senza leggere cosa contengono.
#[test]
fn si_sa_subito_se_una_voce_si_puo_togliere() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/x", MB);
    b.file("Library/Application Support/Una/dati", MB);
    b.file("Documents/viaggio/mare.jpg", MB);
    b.file("Documents/tesi.docx", MB);
    b.file("Vecchio/.ssh/id", MB);
    b.file("Dropbox/x", MB);
    b.file(".zshrc", MB);
    let s = Scena::nuova(b);
    let chiedi = |p: &str| si_puo_togliere(&s.v, s.nodo(p), &s.protetti).unwrap().map(|no| no.chiave().0);
    for p in ["Documents/viaggio", "Documents/viaggio/mare.jpg", "Documents/tesi.docx", "{cache}/Homebrew"] {
        assert_eq!(chiedi(p), None, "{p}");
    }
    // Una cartella che deve restare, ma che si può aprire per scegliere dentro.
    assert_eq!(["Documents", "Library", "{cache}"].map(chiedi), [Some("contiene-protetti"); 3]);
    assert_eq!(["Library/Application Support/Una", ".zshrc", "Vecchio/.ssh"].map(chiedi), [Some("vietato"); 3]);
    assert_eq!(chiedi("Dropbox"), Some("sincronizzato"));
    // Che dentro ci siano delle chiavi si scopre solo leggendola: lo dice l'anteprima.
    assert_eq!((chiedi("Vecchio"), s.salto("Vecchio").map(|s| s.chiave().0)), (None, Some("contiene-protetti")));

    s.b.file("Documents/tesi.docx", 2 * MB);
    std::fs::remove_dir_all(s.b.via("Documents/viaggio")).unwrap();
    assert_eq!(["Documents/tesi.docx", "Documents/viaggio"].map(chiedi), [Some("cambiato"), Some("sparito")]);
    assert_eq!(si_puo_togliere(&s.v, IdNodo(9_999_999), &s.protetti), Err(NientePiano::NumeroInventato));
}

/// La cartella che un programma tiene uguale su più computer può essere proprio quella scelta.
#[test]
fn la_radice_di_una_cartella_sincronizzata_non_si_sceglie() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Lavoro/roba/.stfolder/x", 5);
    b.file("Lavoro/roba/film.mov", MB);
    let s = Scena::nuova(b);
    assert_eq!(s.salto("Lavoro/roba"), Some(Salto::Vietato(Divieto::Sincronizzato)));
}

/// Windows lo dice di ogni cartella, comunque si chiami e anche se i file sono tutti sul computer.
#[test]
fn una_cartella_sincronizzata_dentro_a_un_altra_si_riconosce_dal_sistema() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Lavoro/roba/ditta/x", MB);
    b.file("{cache}/Homebrew/ditta/x", MB);
    let s = Scena::nuova(b);
    let segnata = Truccato(|v| v.sincronizzata = v.nome == "ditta", "-");
    for p in ["Lavoro", "Lavoro/roba", "{cache}/Homebrew"] {
        assert_eq!(s.con(&[p], &Adesso { lettore: &segnata, ..ora(&[]) }).voci[0].salto, Some(Salto::Vietato(Divieto::Sincronizzato)), "{p}");
    }
}

/// Quello che è comparso dopo l'analisi conta come il resto.
#[test]
fn dentro_una_cartella_si_guarda_il_disco_di_adesso() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("Lavoro/roba/film.mov", MB);
    let s = Scena::nuova(b);
    assert_eq!(s.salto("Lavoro/roba"), None);
    s.b.file("Lavoro/roba/chiavi/.ssh/id", 5);
    assert_eq!(s.salto("Lavoro/roba"), Some(Salto::Vietato(Divieto::ContieneProtetti)));
}

/// Il disco vero, con qualche voce truccata.
struct Truccato(fn(&mut Voce), &'static str);
impl Lettore for Truccato {
    fn nome(&self) -> &'static str {
        "truccato"
    }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        if c.ends_with(self.1) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        assert!(!c.ends_with("nuvola"), "entrare in una cartella nel cloud la scarica");
        lettore_del_sistema().leggi(c, &mut |mut v| {
            self.0(&mut v);
            f(v);
        })
    }
}

#[test]
fn solo_cloud_non_si_scarica() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/nuvola/x", MB);
    b.file("{cache}/Homebrew/y", MB);
    let s = Scena::nuova(b);
    let nel_cloud = Truccato(|v| v.solo_cloud = v.nome == "nuvola", "-");
    let p = s.con(&["{cache}/Homebrew"], &Adesso { lettore: &nel_cloud, ..ora(&[]) });
    assert_eq!(p.voci[0].salto, Some(Salto::Vietato(Divieto::Sincronizzato)));
}

/// Spostarla porterebbe con sé anche il disco, ed eliminarla lo svuoterebbe.
#[test]
fn con_un_altro_disco_dentro_non_si_tocca() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/sotto/disco/foto", MB);
    b.file("{cache}/Homebrew/y", MB);
    let s = Scena::nuova(b);
    let montato = Truccato(|v| if v.nome == "disco" { v.tipo = Tipo::Montata }, "-");
    let p = s.con(&["{cache}/Homebrew"], &Adesso { lettore: &montato, ..ora(&[]) });
    assert_eq!(p.voci[0].salto, Some(Salto::AltroDisco));
}

#[test]
fn quello_che_non_si_puo_guardare_si_salta() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/chiusa/x", MB);
    b.file("{cache}/Homebrew/y", MB);
    progetto(&b, "Progetti/sito");
    b.file("Progetti/sito/segreta/x", 5);
    let s = Scena::nuova(b);
    let con = |chiusa, p| s.con(&[p], &Adesso { lettore: &Truccato(|_| (), chiusa), ..ora(&[]) }).voci.remove(0).salto;
    assert_eq!(con("chiusa", "{cache}/Homebrew"), Some(Salto::SenzaPermesso));
    // Non si sa se al progetto si lavora ancora.
    assert_eq!(con("segreta", "Progetti/sito/node_modules"), Some(Salto::SenzaPermesso));
    assert_eq!(con("altra", "{cache}/Homebrew"), None);
}

#[test]
fn un_file_con_due_nomi_non_promette_spazio() {
    let b = Banco::nuovo(Sistema::Macos);
    for c in ["fuori", "dentro", "una", "due"] {
        b.file(&format!("{{cache}}/{c}/unico"), MB);
        b.file(&format!("{{cache}}/{c}/doppio"), 4 * MB);
    }
    let lega = |da: &str, a: &str| {
        fs::create_dir_all(b.via(a).parent().unwrap()).unwrap();
        fs::hard_link(b.via(da), b.via(a)).unwrap();
    };
    lega("{cache}/fuori/doppio", "Documents/altro nome");
    lega("{cache}/dentro/doppio", "{cache}/dentro/a/altro nome");
    lega("{cache}/una/doppio", "{cache}/due/altro nome");
    let s = Scena::nuova(b);
    let voce = |p: &str| s.piano(&[p]).voci.remove(0);

    let fuori = voce("{cache}/fuori");
    assert!(fuori.peso >= 5 * MB && fuori.libera < 2 * MB && fuori.trattenuti >= 4 * MB, "{fuori:?}");
    torna_tutto(&voce("{cache}/dentro"));
    // Da sola una delle due non libera il file che dividono; insieme sì.
    assert!(voce("{cache}/una").trattenuti >= 4 * MB);
    let insieme = s.piano(&["{cache}/una", "{cache}/due"]);
    let libera: u64 = insieme.voci.iter().map(|v| v.libera).sum();
    assert!((10 * MB..11 * MB).contains(&libera), "{insieme:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn una_copia_non_promette_spazio() {
    let b = Banco::nuovo(Sistema::Macos);
    let originale = b.file("Documents/film.mov", 8 * MB);
    let copia = b.via("{cache}/copia/film.mov");
    fs::create_dir_all(copia.parent().unwrap()).unwrap();
    assert!(std::process::Command::new("/bin/cp").arg("-c").args([&originale, &copia]).status().unwrap().success());
    b.file("{cache}/copia/suo", MB);
    let s = Scena::nuova(b);
    for v in s.piano(&["{cache}/copia", "Documents/film.mov"]).voci {
        assert_eq!(v.salto, None);
        assert!(v.libera < 2 * MB && v.trattenuti >= 7 * MB || v.peso < 2 * MB, "{v:?}");
    }
}

#[test]
fn quello_che_e_cambiato_dopo_l_analisi_si_salta() {
    let b = Banco::nuovo(Sistema::Macos);
    for p in ["sparito", "senza progetto", "ripreso", "fermo"] {
        progetto(&b, p);
    }
    for f in ["{temporanei}/grande.tmp", "{temporanei}/altro.tmp", "{cache}/ora un file/x", "{cache}/ora un link/x", "Documents/tesi.docx"] {
        b.file(f, MB);
    }
    let s = Scena::nuova(b);
    let b = &s.b;
    fs::remove_dir_all(b.via("sparito/node_modules")).unwrap();
    fs::remove_file(b.via("senza progetto/package.json")).unwrap();
    b.toccato_tra("ripreso/src/pagina.js", TRA - 1);
    b.file("{temporanei}/grande.tmp", MB + 1);
    fs::remove_dir_all(b.via("{cache}/ora un file")).unwrap();
    b.file("{cache}/ora un file", 5);
    b.file("Documents/tesi.docx", MB + 1);

    assert_eq!(s.salto("sparito/node_modules"), Some(Salto::Sparito));
    for p in ["senza progetto/node_modules", "ripreso/node_modules", "{temporanei}/grande.tmp", "{cache}/ora un file", "Documents/tesi.docx"] {
        assert_eq!(s.salto(p), Some(Salto::Cambiato), "{p}");
    }
    assert_eq!((s.salto("fermo/node_modules"), s.salto("{temporanei}/altro.tmp")), (None, None));
    #[cfg(unix)]
    {
        fs::remove_dir_all(b.via("{cache}/ora un link")).unwrap();
        std::os::unix::fs::symlink(b.via("Documents"), b.via("{cache}/ora un link")).unwrap();
        assert_eq!(s.salto("{cache}/ora un link"), Some(Salto::Vietato(Divieto::Link)));
    }
}

#[test]
fn un_numero_inventato_si_rifiuta_e_i_doppioni_si_contano_una_volta() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/dentro/x", MB);
    let s = Scena::nuova(b);
    let (homebrew, x) = (s.nodo("{cache}/Homebrew"), s.nodo("{cache}/Homebrew/dentro/x"));
    let prova = |scelti: &[IdNodo]| prepara(&s.v, scelti, &s.protetti, &ora(&[]), &Controllo::default());
    assert_eq!(prova(&[homebrew, IdNodo(9_999_999)]).unwrap_err(), NientePiano::NumeroInventato);
    let p = prova(&[x, homebrew, homebrew]).unwrap();
    assert_eq!(p.voci.iter().map(|v| v.nodo).collect::<Vec<_>>(), [homebrew]);
    // La cartella che contiene tutto non si tocca, anche se qualcuno manda il suo numero.
    assert!(matches!(prova(&[IdNodo(0)]).unwrap().voci[0].salto, Some(Salto::Vietato(_))));
}

/// Qualcuno annulla mentre si legge.
struct Interrotto<'a>(&'a Controllo);
impl Lettore for Interrotto<'_> {
    fn nome(&self) -> &'static str {
        "interrotto"
    }
    fn leggi(&self, c: &Path, f: &mut dyn FnMut(Voce)) -> io::Result<()> {
        self.0.annulla();
        lettore_del_sistema().leggi(c, f)
    }
}

#[test]
fn annullando_non_resta_un_anteprima_a_meta() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{cache}/Homebrew/dentro/x", MB);
    b.file("{temporanei}/grande.tmp", MB);
    let s = Scena::nuova(b);
    let (homebrew, file) = (s.nodo("{cache}/Homebrew"), s.nodo("{temporanei}/grande.tmp"));
    let prova = |scelti: &[IdNodo], adesso: &Adesso, c: &Controllo| prepara(&s.v, scelti, &s.protetti, adesso, c).err();
    let c = Controllo::default();
    // Si annulla mentre legge la prima cartella: quello che ha letto fin lì non è il suo peso.
    assert_eq!(prova(&[homebrew], &Adesso { lettore: &Interrotto(&c), ..ora(&[]) }, &c), Some(NientePiano::Annullato));
    assert_eq!(prova(&[file], &ora(&[]), &c), Some(NientePiano::Annullato));
    assert_eq!(prova(&[homebrew, file], &ora(&[]), &Controllo::default()), None);
}

fn un_piano(quando: i64) -> Piano {
    Piano { numero: 0, quando, voci: vec![], app: None }
}

#[test]
fn un_piano_vale_una_volta_sola() {
    let mut piani = Piani::default();
    let primo = piani.metti(un_piano(100)).numero;
    let secondo = piani.metti(un_piano(100)).numero;
    assert_ne!(primo, secondo);
    assert!(piani.prendi(primo, 101).is_none(), "ne è arrivato uno più nuovo");
    assert_eq!(piani.prendi(secondo, 101).unwrap().numero, secondo);
    assert!(piani.prendi(secondo, 101).is_none());
}

#[test]
fn un_piano_vecchio_non_vale() {
    let mut piani = Piani::default();
    for (dopo, vale) in [(0, true), (600, true), (601, false), (-1, false)] {
        let n = piani.metti(un_piano(1000)).numero;
        assert_eq!(piani.prendi(n, 1000 + dopo).is_some(), vale, "{dopo}");
        assert!(piani.prendi(n, 1000).is_none(), "anche quando non vale, è finito");
    }
    // Arriva una nuova analisi.
    let n = piani.metti(un_piano(1000)).numero;
    piani.scade();
    assert!(piani.prendi(n, 1000).is_none());
}

#[test]
fn se_il_deposito_di_bun_arriva_dopo_l_analisi_si_salta() {
    let b = Banco::nuovo(Sistema::Macos);
    b.file("{personale}/.bun/install/cache/react/grande.bin", 2 * MB);
    let s = Scena::nuova(b);
    assert_eq!(s.salto("{personale}/.bun/install/cache"), None);
    s.b.file("{personale}/.bun/install/cache/links/x", 9);
    assert_eq!(s.salto("{personale}/.bun/install/cache"), Some(Salto::Cambiato));
}
