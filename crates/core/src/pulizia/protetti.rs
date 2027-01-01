//! Cosa si può toccare. È vietato tutto quello che non è permesso, anche se una regola o la finestra sbagliano.
//!
//! Ogni percorso si guarda due volte: per nome, partendo da quello che scrive il sistema e non da chi chiede,
//! e per identità sul disco, che resta la stessa qualunque nome si usi.

use super::{Livello, Posti, guarda, posti::Base, sincronizzato};
use crate::app::DaTogliere;
use orbita_platform::{Guardata, IdFile, Tipo, Voce};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsStr,
    io,
    path::{Component, Path, PathBuf},
};

/// Com'era un file quando lo si è guardato: se cambia, non è più quello che l'utente ha scelto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identita {
    pub id: IdFile,
    pub tipo: Tipo,
    pub logica: u64,
    pub modificata: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// Una regola lo riconosce.
    Regola,
    /// L'utente ha scelto proprio questo file o questa cartella.
    Scelta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Divieto {
    NonPermesso,
    Protetto,
    /// Una cartella che deve restare: contiene qualcosa di protetto, o è di quelle che ogni utente ha. Il resto di quello che contiene si può toccare.
    ContieneProtetti,
    /// Per arrivarci si passa da un collegamento, che può portare ovunque.
    Link,
    /// iCloud, OneDrive e simili: toglierlo da qui lo toglie da ogni computer.
    Sincronizzato,
    /// Sparito, o chiuso a Orbita.
    NonSiLegge(io::ErrorKind),
}

/// Posti fatti per essere svuotati, dentro la cartella personale: il contenuto sì, la cartella no.
const DA_SVUOTARE: &[(Base, &str)] = &[(Base::Cache, ""), (Base::Log, ""), (Base::Temporanei, ""), (Base::Locale, "Temp"), (Base::Locale, "CrashDumps")];

/// Cartelle che si possono togliere intere. `*` è una cartella qualsiasi, «nome-*» una che comincia così.
const INTERE: &[(Base, &str)] = &[
    (Base::Personale, ".npm/_cacache"),
    (Base::Personale, ".cargo/registry/cache"),
    (Base::Personale, ".cargo/registry/src"),
    (Base::Personale, ".cargo/git/db"),
    (Base::Personale, ".cargo/git/checkouts"),
    (Base::Personale, ".gradle/caches"),
    (Base::Personale, "Library/Developer/Xcode/DerivedData"),
    (Base::Personale, ".bun/install/cache"),
    (Base::Locale, "npm-cache/_cacache"),
    (Base::Locale, "Yarn/Cache"),
    (Base::Locale, "go-build"),
    // Solo i browser: accanto ci sono i profili con gli accessi salvati.
    (Base::Locale, "ms-playwright/chromium-*"),
    (Base::Locale, "ms-playwright/chromium_*"),
    (Base::Locale, "ms-playwright/firefox-*"),
    (Base::Locale, "ms-playwright/firefox_*"),
    (Base::Locale, "ms-playwright/webkit-*"),
    (Base::Locale, "ms-playwright/webkit_*"),
    (Base::Locale, "ms-playwright/ffmpeg-*"),
    (Base::Locale, "ms-playwright/ffmpeg_*"),
    (Base::Locale, "pip/Cache"),
    (Base::Locale, "Google/Chrome/User Data/*/Cache"),
    (Base::Locale, "Google/Chrome/User Data/*/Code Cache"),
    (Base::Locale, "Mozilla/Firefox/Profiles/*/cache2"),
];

/// Nella cartella personale non si toccano mai. Il resto di Library e AppData è chiuso comunque: questi si riconoscono
/// anche per identità, se qualcuno ci arriva con un altro nome.
const MAI: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".aws",
    ".kube",
    ".Trash",
    "Applications",
    "Library/Keychains",
    "Library/Mail",
    "Library/Messages",
    "Library/Photos",
    "Library/Mobile Documents",
    "Library/CloudStorage",
    "Library/Application Support",
    "Library/Preferences",
    "Library/Containers",
    "Library/Group Containers",
    "AppData/Roaming",
    "AppData/Local/Microsoft",
    "AppData/Local/Packages",
];

/// Le cartelle di ogni utente: si tocca quello che c'è dentro, mai loro.
const DI_SERIE: &[&str] = &[
    "desktop", "documents", "downloads", "movies", "music", "pictures", "public", "videos", "sites", "contacts", "favorites", "links", "saved games", "searches", "3d objects",
];

/// Cartelle sincronizzate, dal nome che danno i loro programmi: ovunque siano.
const SINCRONIZZATE: &[&str] = &[
    "onedrive", "dropbox", "google drive", "googledrive", "my drive", "il mio drive", "icloud drive", "nextcloud", "owncloud", "pcloud", "pclouddrive", "pcloud drive", "proton drive", "kdrive",
    "synologydrive", "synology drive", "creative cloud files",
];
/// Come sopra, ma questi nomi vogliono dire anche altro: valgono solo dove li mette il programma, nella cartella personale.
const SINCRONIZZATE_IN_CASA: &[&str] = &["icloud", "mega", "box", "sync", "seafile"];

/// Quello che i programmi lasciano nella cartella che tengono uguale su più computer, comunque si chiami:
/// Syncthing, Resilio, Dropbox, Google Drive (due), Synology Drive.
const SEGNI: &[&str] = &[".stfolder", ".sync", ".dropbox.cache", ".tmp.driveupload", ".tmp.drivedownload", ".synologyworkingdirectory"];
/// Nextcloud e ownCloud: in mezzo c'è un codice.
const SEGNI_CON_CODICE: &[(&str, &str)] = &[(".sync_", ".db"), ("._sync_", ".db")];

/// Chiavi e storie dei progetti: non si toccano in nessuna cartella.
const SEGRETI: &[&str] = &[".ssh", ".gnupg", ".aws", ".kube", ".git", ".hg", ".svn"];
/// Di queste non se ne va nessuna nemmeno insieme alla cartella che le contiene. La storia di un progetto invece segue il progetto.
const CHIAVI: &[&str] = &[".ssh", ".gnupg", ".aws", ".kube"];
/// Dati dei browser che stanno accanto alle loro cache.
const DEL_BROWSER: &[&str] = &["cookies", "login data", "local state", "web data", "bookmarks", "history", "preferences", "indexeddb", "local storage"];

/// Cartelle che per chi le usa sono un documento solo: a mano si tolgono intere, mai un pezzo.
const DOCUMENTI: &[&str] = &["imovielibrary", "theater", "fcpbundle", "logicx", "band", "utm", "pvm", "vmwarevm", "lrlibrary", "lrdata", "rtfd", "pages", "numbers", "key"];
/// Le raccolte di una vita e i backup: non si toccano, e non se ne vanno nemmeno insieme alla cartella che li contiene.
const RACCOLTE: &[&str] = &["photoslibrary", "photolibrary", "aplibrary", "musiclibrary", "tvlibrary", "sparsebundle", "backupbundle"];
/// I programmi si disinstallano, non si buttano.
const PROGRAMMI: &[&str] = &["app", "bundle", "framework", "plugin", "kext"];

const ORBITA: &str = "com.orbita.desktop";

/// Che posto è, guardando solo il nome.
enum Zona {
    /// Dove le regole possono arrivare: cache, log, temporanei.
    Aperta,
    /// Cartelle dell'utente.
    Libera { nascosta: bool },
    /// Un documento fatto a cartella: lui sì, quello che contiene no.
    Documento,
    Chiusa(Divieto),
}

/// Quello che si può dire di un percorso senza guardare il disco.
pub(crate) struct Nomi {
    /// Già pronti per il confronto: vedi [`piega`].
    basi: Vec<(Base, Vec<String>)>,
}

pub struct Protetti {
    nomi: Nomi,
    /// Non si tocca né questo né quello che c'è dentro.
    interi: HashSet<IdFile>,
    /// Le cartelle che portano a un posto protetto o a uno da svuotare.
    contenitori: HashSet<IdFile>,
    /// I dischi su cui stanno i posti noti: gli altri non si toccano.
    volumi: HashSet<u64>,
}

impl Protetti {
    pub fn del_sistema(posti: &Posti) -> Protetti {
        #[cfg(target_os = "macos")]
        let sistema: Vec<PathBuf> = ["/System", "/Library", "/Applications", "/usr", "/bin", "/sbin", "/opt", "/cores", "/Volumes", "/private/etc", "/private/var/db", "/private/var/root"].map(Into::into).into();
        #[cfg(windows)]
        let sistema: Vec<PathBuf> = {
            let (programmi, windows) = orbita_platform_windows::cartelle_note().unwrap_or_default();
            programmi.into_iter().chain(windows).chain(std::env::var_os("ProgramData").map(PathBuf::from)).collect()
        };
        #[cfg(not(any(target_os = "macos", windows)))]
        let sistema: Vec<PathBuf> = ["/usr", "/etc", "/var", "/opt", "/boot"].map(Into::into).into();
        Protetti::con(posti, &sistema)
    }

    /// `sistema` sono le cartelle da non toccare fuori da quella personale.
    pub fn con(posti: &Posti, sistema: &[PathBuf]) -> Protetti {
        let id = |via: &Path| guarda(via).ok().flatten()?.voce.id;
        let noti = || Base::TUTTE.into_iter().filter_map(|b| posti.base(b));

        let mai: Vec<PathBuf> = MAI.iter().map(|m| unisci(&posti.personale, m)).collect();
        let interi = sistema.iter().chain(&mai).filter_map(|via| id(via)).collect();

        // Quello che sta sopra a un posto noto non si tocca, e nemmeno i posti da svuotare.
        let mut sopra: HashSet<PathBuf> = HashSet::new();
        let mut segna = |via: &Path, compreso: bool| sopra.extend(via.ancestors().skip(usize::from(!compreso)).map(Path::to_path_buf));
        noti().for_each(|via| segna(via, true));
        sistema.iter().chain(&mai).for_each(|via| segna(via, false));
        for (b, dentro) in DA_SVUOTARE {
            posti.base(*b).into_iter().for_each(|via| segna(&unisci(via, dentro), true));
        }
        for (b, dentro) in INTERE {
            // Fino alla prima cartella qualsiasi, che non ha un nome da cercare.
            let (fino, compresa) = dentro.split_once("/*").map_or((*dentro, false), |(prima, _)| (prima, true));
            posti.base(*b).into_iter().for_each(|via| segna(&unisci(via, fino), compresa));
        }

        Protetti {
            nomi: Nomi::nuovi(posti),
            interi,
            contenitori: sopra.iter().filter_map(|via| id(via)).collect(),
            volumi: noti().filter_map(id).map(|i| i.volume).collect(),
        }
    }

    /// Si può toccare? Guarda il disco adesso, e se sì dice com'è.
    pub fn permette(&self, via: &Path, motivo: Motivo) -> Result<Identita, Divieto> {
        if !scritto_bene(via) {
            return Err(Divieto::NonPermesso);
        }
        if via.parent().is_none() {
            return Err(Divieto::ContieneProtetti);
        }
        let g = match guarda(via) {
            Ok(Some(g)) => g,
            Ok(None) => return Err(Divieto::Link),
            Err(e) => return Err(Divieto::NonSiLegge(e.kind())),
        };
        let zona = pezzi(&g.via).map_or(Zona::Chiusa(Divieto::NonPermesso), |p| self.nomi.zona(&p));
        if g.voce.solo_cloud || matches!(zona, Zona::Chiusa(Divieto::Sincronizzato)) {
            return Err(Divieto::Sincronizzato);
        }
        let id = g.voce.id.ok_or(Divieto::NonPermesso)?;
        if self.contenitori.contains(&id) {
            return Err(Divieto::ContieneProtetti);
        }
        for su in g.via.ancestors().filter(|su| su.parent().is_some()) {
            match guarda(su) {
                Ok(Some(Guardata { voce: Voce { id: Some(id), .. }, .. })) if !self.interi.contains(&id) => {}
                Ok(Some(_)) => return Err(Divieto::Protetto),
                Ok(None) => return Err(Divieto::Link),
                // Sopra alla cartella personale alcune cartelle non si lasciano guardare: il nome è già stato controllato.
                Err(_) if !self.nomi.dentro_una_base(su) => {}
                Err(e) => return Err(Divieto::NonSiLegge(e.kind())),
            }
        }
        if !self.volumi.contains(&id.volume) {
            return Err(Divieto::NonPermesso);
        }
        match (zona, motivo) {
            (Zona::Chiusa(divieto), _) => Err(divieto),
            (Zona::Aperta | Zona::Libera { .. }, Motivo::Regola) if matches!(g.voce.tipo, Tipo::File | Tipo::Cartella) => Ok(()),
            (Zona::Libera { nascosta: false } | Zona::Documento, Motivo::Scelta) if matches!(g.voce.tipo, Tipo::File | Tipo::Cartella) => Ok(()),
            _ => Err(Divieto::NonPermesso),
        }?;
        match self.nomi.sincronizzata(&g.via, &mut HashMap::new()) {
            Ok(false) => {}
            Ok(true) => return Err(Divieto::Sincronizzato),
            Err(e) => return Err(Divieto::NonSiLegge(e.kind())),
        }
        Ok(Identita { id, tipo: g.voce.tipo, logica: g.voce.logica, modificata: g.voce.modificata })
    }

    /// Per disinstallare: passa l'app scelta, o uno dei suoi posti, e nient'altro. Sono in cartelle che a
    /// [`Protetti::permette`] restano chiuse: qui si entra solo per quei nomi, e il disco si guarda come sempre.
    pub fn permette_app(&self, via: &Path, d: &DaTogliere) -> Result<Identita, Divieto> {
        let nomi = pezzi(via).filter(|_| scritto_bene(via)).ok_or(Divieto::NonPermesso)?;
        let suoi = std::iter::once(d.app()).chain(d.residui().iter().map(|(v, _)| v.as_path()));
        if !suoi.into_iter().any(|v| pezzi(v).as_ref() == Some(&nomi)) {
            return Err(Divieto::NonPermesso);
        }
        let g = match guarda(via) {
            Ok(Some(g)) => g,
            Ok(None) => return Err(Divieto::Link),
            Err(e) => return Err(Divieto::NonSiLegge(e.kind())),
        };
        // Se il sistema lo chiama in un altro modo, si è finiti altrove.
        if pezzi(&g.via).as_ref() != Some(&nomi) {
            return Err(Divieto::NonPermesso);
        }
        if g.voce.solo_cloud {
            return Err(Divieto::Sincronizzato);
        }
        let id = g.voce.id.ok_or(Divieto::NonPermesso)?;
        if self.contenitori.contains(&id) {
            return Err(Divieto::ContieneProtetti);
        }
        if self.interi.contains(&id) {
            return Err(Divieto::Protetto);
        }
        for su in g.via.ancestors().skip(1).filter(|su| su.parent().is_some()) {
            match guarda(su) {
                Ok(Some(_)) => {}
                Ok(None) => return Err(Divieto::Link),
                Err(_) if !self.nomi.dentro_una_base(su) => {}
                Err(e) => return Err(Divieto::NonSiLegge(e.kind())),
            }
        }
        if !self.volumi.contains(&id.volume) || !matches!(g.voce.tipo, Tipo::File | Tipo::Cartella) {
            return Err(Divieto::NonPermesso);
        }
        match self.nomi.sincronizzata(&g.via, &mut HashMap::new()) {
            Ok(false) => {}
            Ok(true) => return Err(Divieto::Sincronizzato),
            Err(e) => return Err(Divieto::NonSiLegge(e.kind())),
        }
        Ok(Identita { id, tipo: g.voce.tipo, logica: g.voce.logica, modificata: g.voce.modificata })
    }
}

impl Nomi {
    pub(crate) fn nuovi(posti: &Posti) -> Nomi {
        Nomi { basi: Base::TUTTE.into_iter().filter_map(|b| Some((b, pezzi(posti.base(b)?)?))).collect() }
    }

    /// Per nome va bene. Resta da guardare il disco, con [`Protetti::permette`].
    pub(super) fn una_regola_puo(&self, via: &Path) -> bool {
        scritto_bene(via) && pezzi(via).is_some_and(|p| matches!(self.zona(&p), Zona::Aperta | Zona::Libera { .. }))
    }

    /// Come sopra, per un file grande che nessuna regola riconosce.
    pub(super) fn si_puo_scegliere(&self, via: &Path) -> Result<(), Divieto> {
        match pezzi(via).filter(|_| scritto_bene(via)).map(|p| self.zona(&p)) {
            Some(Zona::Libera { nascosta: false }) => Ok(()),
            Some(Zona::Documento) => Err(Divieto::Protetto),
            Some(Zona::Chiusa(divieto)) => Err(divieto),
            _ => Err(Divieto::NonPermesso),
        }
    }

    /// Come sopra, per quello che si sceglie intero: anche un documento fatto a cartella va bene.
    pub(crate) fn a_mano(&self, via: &Path) -> Result<(), Divieto> {
        match pezzi(via).filter(|_| scritto_bene(via)).map(|p| self.zona(&p)) {
            Some(Zona::Libera { nascosta: false } | Zona::Documento) => Ok(()),
            Some(Zona::Chiusa(divieto)) => Err(divieto),
            _ => Err(Divieto::NonPermesso),
        }
    }

    /// Sta in una cartella uguale su più computer? Il nome si guarda in [`Nomi::zona`]; qui i segni sul disco.
    /// `viste` serve a chi chiede per tanti file di seguito, per non riaprire le stesse cartelle.
    pub(crate) fn sincronizzata(&self, via: &Path, viste: &mut HashMap<PathBuf, bool>) -> io::Result<bool> {
        if sincronizzato(via)? {
            return Ok(true);
        }
        let Some((_, casa)) = self.basi.iter().find(|(b, _)| *b == Base::Personale) else { return Ok(false) };
        for su in via.ancestors().skip(1).take_while(|su| pezzi(su).is_some_and(|p| p.len() > casa.len() && p.starts_with(casa))) {
            let segnata = match viste.get(su) {
                Some(s) => *s,
                None => {
                    let s = ha_un_segno(su)?;
                    viste.insert(su.to_path_buf(), s);
                    s
                }
            };
            if segnata {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn dentro_una_base(&self, via: &Path) -> bool {
        pezzi(via).is_some_and(|p| self.basi.iter().any(|(_, b)| p.starts_with(b)))
    }

    /// Dal nome, un pezzo di percorso alla volta. Quello che non si riconosce è chiuso.
    fn zona(&self, via: &[String]) -> Zona {
        let sotto = |quale| self.basi.iter().find(|(b, _)| *b == quale).and_then(|(_, b)| via.strip_prefix(b.as_slice()));
        let ha = |nomi: &[&str], dove: &[String]| dove.iter().any(|p| nomi.contains(&p.as_str()));

        let aperta = DA_SVUOTARE.iter().find_map(|(b, dentro)| {
            let resto = combacia(sotto(*b)?, dentro)?;
            // Le cache di macOS e quelle di Orbita restano dove sono.
            let di_altri = |p: &String| !(*b != Base::Log && p.starts_with("com.apple.")) && p != ORBITA;
            Some(resto.first().is_some_and(di_altri).then_some(resto))
        });
        let aperta = aperta.or_else(|| INTERE.iter().find_map(|(b, dentro)| combacia(sotto(*b)?, dentro).map(Some)));
        if let Some(dentro) = aperta {
            return match dentro {
                Some(dentro) if !ha(SEGRETI, dentro) && !ha(DEL_BROWSER, dentro) => Zona::Aperta,
                _ => Zona::Chiusa(Divieto::Protetto),
            };
        }

        let Some(dentro) = sotto(Base::Personale) else { return Zona::Chiusa(Divieto::NonPermesso) };
        let Some(primo) = dentro.first() else { return Zona::Chiusa(Divieto::ContieneProtetti) };
        let nel_cloud = primo == "library" && dentro.get(1).is_some_and(|p| p == "mobile documents" || p == "cloudstorage");
        let in_casa = SINCRONIZZATE.iter().chain(SINCRONIZZATE_IN_CASA).any(|s| nome_di(primo, s));
        if nel_cloud || in_casa || dentro.iter().any(|p| SINCRONIZZATE.iter().any(|s| nome_esatto(p, s))) {
            return Zona::Chiusa(Divieto::Sincronizzato);
        }
        let chiusa = primo.starts_with('.') || primo.starts_with("ntuser") || ["library", "appdata", "applications"].contains(&primo.as_str());
        let nascosta = dentro.iter().any(|p| p.starts_with('.'));
        // Il primo pacchetto che si incontra: quello che c'è dopo è un suo pezzo.
        let documento = match dentro.iter().position(|p| di_tipo(p, DOCUMENTI) || di_tipo(p, RACCOLTE) || di_tipo(p, PROGRAMMI)) {
            Some(i) if i + 1 == dentro.len() && di_tipo(&dentro[i], DOCUMENTI) && !nascosta => true,
            Some(_) => return Zona::Chiusa(Divieto::Protetto),
            None => false,
        };
        if chiusa || ha(SEGRETI, dentro) {
            return Zona::Chiusa(Divieto::Protetto);
        }
        if dentro.len() == 1 && DI_SERIE.contains(&primo.as_str()) {
            return Zona::Chiusa(Divieto::ContieneProtetti);
        }
        if documento { Zona::Documento } else { Zona::Libera { nascosta } }
    }
}

/// Di chi è una cosa che nessuna regola riconosce, dai primi due nomi dentro la cartella personale.
pub(crate) fn di_chi_e(primo: &str, secondo: Option<&str>) -> Livello {
    let primo = piega(primo);
    let nel_cloud = primo == "library" && secondo.map(piega).is_some_and(|s| s == "mobile documents" || s == "cloudstorage");
    let di_app = primo.starts_with('.') || primo.starts_with("ntuser") || ["library", "appdata", "applications"].contains(&primo.as_str());
    if di_app && !nel_cloud { Livello::Bloccato } else { Livello::Rosso }
}

/// Una cartella scelta a mano si porta dietro tutto: questa cosa, trovata lì dentro, la ferma?
pub(super) fn resta_dov_e(v: &Voce) -> Option<Divieto> {
    let nome = piega(&v.nome);
    let cartella = v.tipo == Tipo::Cartella;
    // Le cartelle vere hanno almeno una maiuscola; «dropbox» dentro un progetto è un pezzo di codice.
    let ha_una_maiuscola = || v.nome.to_string_lossy().chars().any(char::is_uppercase);
    if e_un_segno(&nome) || cartella && SINCRONIZZATE.iter().any(|s| nome_esatto(&nome, s)) && ha_una_maiuscola() {
        return Some(Divieto::Sincronizzato);
    }
    (cartella && (CHIAVI.contains(&nome.as_str()) || di_tipo(&nome, RACCOLTE))).then_some(Divieto::ContieneProtetti)
}

fn di_tipo(nome: &str, tipi: &[&str]) -> bool {
    nome.rsplit_once('.').is_some_and(|(_, e)| tipi.contains(&e))
}

/// «OneDrive», «OneDrive - Ditta», «Dropbox (Personale)», ma non «boxe».
fn nome_di(nome: &str, programma: &str) -> bool {
    nome.strip_prefix(programma).is_some_and(|resto| !resto.starts_with(char::is_alphanumeric) || programma == "icloud")
}

/// Come sopra, ma «dropbox-clone» è un'altra cosa: lontano dalla cartella personale può essere un progetto.
fn nome_esatto(nome: &str, programma: &str) -> bool {
    nome.strip_prefix(programma).is_some_and(|resto| resto.is_empty() || resto.starts_with(" (") || resto.starts_with(" - "))
}

fn ha_un_segno(cartella: &Path) -> io::Result<bool> {
    for v in std::fs::read_dir(cartella)? {
        if e_un_segno(&piega(v?.file_name())) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn e_un_segno(nome: &str) -> bool {
    SEGNI.contains(&nome) || SEGNI_CON_CODICE.iter().any(|(inizio, fine)| nome.starts_with(inizio) && nome.ends_with(fine))
}

/// Quello che resta di `via` dopo `modello`, se comincia così. `*` vale per un nome qualsiasi.
fn combacia<'a>(via: &'a [String], modello: &str) -> Option<&'a [String]> {
    modello.split('/').filter(|m| !m.is_empty()).try_fold(via, |via, m| {
        let (primo, resto) = via.split_first()?;
        (m.strip_suffix('*').map_or_else(|| piega(m) == *primo, |inizio| primo.starts_with(&piega(inizio)))).then_some(resto)
    })
}

fn unisci(base: &Path, dentro: &str) -> PathBuf {
    // Un pezzo alla volta, così su Windows le barre sono quelle giuste.
    base.components().chain(Path::new(dentro).components()).collect()
}

/// Assoluto, su un disco, senza giri. Su Windows niente nomi che il sistema legge in un altro modo.
fn scritto_bene(via: &Path) -> bool {
    via.has_root()
        && via.is_absolute()
        && via.components().all(|c| match c {
            Component::Prefix(p) => matches!(p.kind(), std::path::Prefix::Disk(_)),
            Component::RootDir => true,
            Component::Normal(nome) => !cfg!(windows) || nome.to_str().is_some_and(|n| !n.ends_with(['.', ' ']) && !n.contains(['/', ':', '*', '?', '"', '<', '>', '|'])),
            Component::CurDir | Component::ParentDir => false,
        })
}

/// I pezzi del percorso, pronti da confrontare. `None` se un nome non è testo: un posto noto non si chiama così.
fn pezzi(via: &Path) -> Option<Vec<String>> {
    via.components().map(|c| c.as_os_str().to_str().map(piega)).collect()
}

/// Mac e Windows non distinguono maiuscole e minuscole. Passare dalle maiuscole unisce anche lettere come «ſ» e «s».
fn piega(nome: impl AsRef<OsStr>) -> String {
    nome.as_ref().to_string_lossy().to_uppercase().to_lowercase()
}

