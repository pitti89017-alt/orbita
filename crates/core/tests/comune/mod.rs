//! Un computer di prova: cartelle vere con file veri, e l'analisi vera sopra.
#![allow(dead_code)]

pub mod computer;
pub mod prova;

use orbita_core::{
    Albero, Analisi, Controllo, Dettagli, Disco, Genere, IdNodo, Luoghi, Progresso, Ruolo, Vista, Volume, analizza, conto, lettore_del_sistema,
    pulizia::{Adesso, Candidato, Piano, Posti, Protetti, Regola, Salto, Sistema, candidati, chi_c_e, percorso_vero, prepara, tutte_le_regole},
};
use orbita_platform::{Aperta, Cestino, IdFile, Lettore, Rifiuto};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const MB: u64 = 1 << 20;
pub const GIORNO: i64 = 86_400;

pub struct Banco {
    _dove: tempfile::TempDir,
    pub radice: PathBuf,
    pub posti: Posti,
}

pub fn adesso() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}

pub fn di_sistema(s: Sistema) -> Vec<Regola> {
    tutte_le_regole().regole.iter().filter(|r| r.sistema == s || r.sistema == Sistema::Tutti).cloned().collect()
}

/// Una volta sola: la vista vuole un elenco che resta.
pub fn regole_mac() -> &'static [Regola] {
    static R: std::sync::OnceLock<Vec<Regola>> = std::sync::OnceLock::new();
    R.get_or_init(|| di_sistema(Sistema::Macos))
}

/// L'analisi del computer di prova, come se fosse fatta tra `tra_giorni` giorni.
pub fn vista(b: &Banco, tra_giorni: i64) -> Vista {
    vista_con(b, tra_giorni, lettore_del_sistema())
}

pub fn vista_con(b: &Banco, tra_giorni: i64, lettore: &dyn Lettore) -> Vista {
    let disco = Banco::disco();
    let albero = b.leggi(lettore);
    let totale = albero.nodo(albero.radice()).unwrap().totali;
    let conto = conto(&disco, &disco, &totale, Dettagli::default());
    let luoghi = Luoghi { personale: Some(b.posti.personale.clone()), posti: b.posti.clone(), ..Default::default() };
    Vista::con_regole(Analisi { quando: adesso() + tra_giorni * GIORNO, disco, conto, albero }, &luoghi, regole_mac())
}

impl Banco {
    /// Le cartelle hanno i nomi del sistema chiesto, qualunque sia quello che fa il test.
    pub fn nuovo(sistema: Sistema) -> Banco {
        let dove = tempfile::tempdir().unwrap();
        let radice = percorso_vero(dove.path()).unwrap();
        let casa = radice.join("Users").join("io");
        let sotto = |p: &str| {
            let via = casa.join(p.split('/').collect::<PathBuf>());
            fs::create_dir_all(&via).unwrap();
            Some(via)
        };
        let posti = match sistema {
            Sistema::Windows => Posti { cache: None, log: None, temporanei: sotto("AppData/Local/Temp"), locale: sotto("AppData/Local"), personale: casa },
            _ => {
                let temporanei = radice.join("T");
                fs::create_dir_all(&temporanei).unwrap();
                Posti { cache: sotto("Library/Caches"), log: sotto("Library/Logs"), temporanei: Some(temporanei), locale: None, personale: casa }
            }
        };
        Banco { _dove: dove, radice, posti }
    }

    /// `{cache}/a/b` diventa il percorso vero, `{personale}` si può lasciare fuori.
    pub fn via(&self, p: &str) -> PathBuf {
        let (base, resto) = match p.strip_prefix('{').and_then(|p| p.split_once('}')) {
            Some(("cache", r)) => (self.posti.cache.as_ref(), r),
            Some(("log", r)) => (self.posti.log.as_ref(), r),
            Some(("temporanei", r)) => (self.posti.temporanei.as_ref(), r),
            Some(("locale", r)) => (self.posti.locale.as_ref(), r),
            Some(("personale", r)) => (Some(&self.posti.personale), r),
            _ => (Some(&self.posti.personale), p),
        };
        let base = base.unwrap_or_else(|| panic!("{p} non c'è su questo sistema")).clone();
        resto.split('/').filter(|p| !p.is_empty()).fold(base, |v, p| v.join(p))
    }

    pub fn file(&self, p: &str, byte: u64) -> PathBuf {
        let via = self.via(p);
        fs::create_dir_all(via.parent().unwrap()).unwrap();
        // Dati che non si possono comprimere né lasciare vuoti: il disco deve occupare spazio davvero.
        let dati: Vec<u8> = (0..byte).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        fs::write(&via, dati).unwrap();
        via
    }

    /// Come se il file fosse stato cambiato tra `giorni` giorni.
    pub fn toccato_tra(&self, p: &str, giorni: i64) {
        let quando = SystemTime::now() + Duration::from_secs((giorni * GIORNO) as u64);
        fs::File::options().write(true).open(self.via(p)).unwrap().set_modified(quando).unwrap();
    }

    /// Tutto quello che c'è lì dentro, cartelle comprese, come se fosse fermo da `giorni` giorni: serve a provare con l'orologio vero.
    pub fn invecchia(&self, p: &str, giorni: i64) {
        let quando = SystemTime::now() - Duration::from_secs((giorni * GIORNO) as u64);
        let mut da_vedere = vec![self.via(p)];
        while let Some(v) = da_vedere.pop() {
            if v.is_dir() {
                da_vedere.extend(fs::read_dir(&v).unwrap().map(|f| f.unwrap().path()));
            }
            data(&v, quando);
        }
    }

    pub fn disco() -> Disco {
        let dati = Volume { nome: "Prova".into(), punto: if cfg!(windows) { r"C:\" } else { "/" }.into(), usati: 0, ruolo: Ruolo::Dati };
        Disco::nuovo(1 << 40, 1 << 39, dati, vec![])
    }

    pub fn analizza(&self) -> Albero {
        self.leggi(lettore_del_sistema())
    }

    fn leggi(&self, lettore: &dyn Lettore) -> Albero {
        analizza(&self.radice, lettore, 2, &Controllo::default(), &Progresso::default()).unwrap().albero
    }

    pub fn trova(&self, a: &Albero, regole: &[Regola], tra_giorni: i64) -> Vec<Candidato> {
        candidati(a, &Self::disco(), &self.posti, regole, adesso() + tra_giorni * GIORNO)
    }

    /// I percorsi dei candidati, scritti a partire da questo computer di prova.
    pub fn nomi(&self, a: &Albero, trovati: &[Candidato]) -> BTreeSet<String> {
        trovati.iter().map(|c| self.nome(&a.via(c.nodo).unwrap())).collect()
    }

    pub fn nome(&self, via: &Path) -> String {
        via.strip_prefix(&self.radice).unwrap().components().map(|c| c.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("/")
    }
}

/// Windows apre una cartella per cambiarle la data solo se glielo si chiede così.
fn data(via: &Path, quando: SystemTime) {
    let mut o = fs::File::options();
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(o.write(true), 0x0200_0000);
    #[cfg(not(windows))]
    o.read(true);
    o.open(via).unwrap().set_modified(quando).unwrap();
}

/// Tra quanti giorni si fa finta di guardare: così i file appena scritti sono fermi da un pezzo.
pub const TRA: i64 = 120;

/// Il computer di prova, la sua analisi e quello che non si può toccare.
pub struct Scena {
    pub b: Banco,
    pub v: Vista,
    pub protetti: Protetti,
}

impl Scena {
    /// Con l'orologio vero: quello che si sposta cambia le date adesso, non quattro mesi prima.
    pub fn oggi(b: Banco) -> Scena {
        Scena { v: vista(&b, 0), protetti: Protetti::con(&b.posti, &[]), b }
    }

    pub fn nuova(b: Banco) -> Scena {
        Scena { v: vista(&b, TRA), protetti: Protetti::con(&b.posti, &[]), b }
    }

    pub fn nodo(&self, p: &str) -> IdNodo {
        let (a, cercata) = (&self.v.analisi().albero, self.b.nome(&self.b.via(p)));
        let uguale = |i: &u32| a.nodo(IdNodo(*i)).unwrap().genere != Genere::AltriFile && self.b.nome(&a.via(IdNodo(*i)).unwrap()) == cercata;
        IdNodo((0..a.nodi() as u32).find(uguale).unwrap_or_else(|| panic!("{p} non è nell'analisi")))
    }

    pub fn con(&self, scelti: &[&str], ora: &Adesso) -> Piano {
        prepara(&self.v, &scelti.iter().map(|p| self.nodo(p)).collect::<Vec<_>>(), &self.protetti, ora, &Controllo::default()).unwrap()
    }

    pub fn piano(&self, scelti: &[&str]) -> Piano {
        self.con(scelti, &ora(&[]))
    }

    pub fn salto(&self, p: &str) -> Option<Salto> {
        self.piano(&[p]).voci.remove(0).salto
    }
}

pub fn ora(aperte: &[(&str, &str)]) -> Adesso<'static> {
    let aperte = aperte.iter().map(|(nome, chi)| Aperta { nome: nome.to_string(), chi: chi.to_string() }).collect();
    Adesso { quando: adesso() + TRA * GIORNO, aperte: Some(aperte), ..Adesso::del_sistema() }
}

pub fn progetto(b: &Banco, p: &str) {
    b.file(&format!("{p}/package.json"), 5);
    b.file(&format!("{p}/src/pagina.js"), 5);
    b.file(&format!("{p}/node_modules/a/grande.bin"), 2 * MB);
    b.file(&format!("{p}/node_modules/a/piccolo"), 9);
}

/// Tutto quello che si può vedere di una cartella: nomi, date e contenuto.
pub fn impronta(d: &Path) -> BTreeMap<String, (SystemTime, Vec<u8>)> {
    let (mut tutto, mut da_vedere) = (BTreeMap::new(), vec![d.to_path_buf()]);
    while let Some(d) = da_vedere.pop() {
        for f in fs::read_dir(&d).unwrap().map(|f| f.unwrap().path()) {
            let m = fs::symlink_metadata(&f).unwrap();
            tutto.insert(f.to_str().unwrap().into(), (m.modified().unwrap(), if m.is_file() { fs::read(&f).unwrap() } else { vec![] }));
            if m.is_dir() {
                da_vedere.push(f);
            }
        }
    }
    tutto
}

type Gancio<T = ()> = Box<dyn Fn(&Path) -> T + Send + Sync>;

/// Un Cestino di prova: una cartella vera, con spostamenti veri. Quello del sistema si prova a parte, sulle macchine di GitHub.
pub struct CestinoDiProva {
    pub dove: PathBuf,
    /// Quello che succede un attimo prima e un attimo dopo ogni spostamento nel Cestino.
    pub prima: Gancio,
    pub dopo: Gancio,
    pub rifiuta: fn(&Path) -> Option<Rifiuto>,
    /// Quello che succede prima di rimettere a posto o di eliminare, e se il sistema a quel punto non vuole.
    pub ferma: Gancio<Option<Rifiuto>>,
}

impl CestinoDiProva {
    pub fn nuovo(dove: PathBuf) -> CestinoDiProva {
        fs::create_dir_all(&dove).unwrap();
        CestinoDiProva { dove, prima: Box::new(|_| ()), dopo: Box::new(|_| ()), rifiuta: |_| None, ferma: Box::new(|_| None) }
    }

    pub fn dentro(&self) -> BTreeSet<String> {
        fs::read_dir(&self.dove).unwrap().map(|v| v.unwrap().file_name().into_string().unwrap()).collect()
    }
}

impl Cestino for CestinoDiProva {
    fn pronto(&self) -> Result<(), Rifiuto> {
        Ok(fs::read_dir(&self.dove).map(|_| ())?)
    }

    fn sposta(&self, via: &Path) -> Result<PathBuf, Rifiuto> {
        (self.prima)(via);
        if let Some(no) = (self.rifiuta)(via) {
            return Err(no);
        }
        let nome = via.file_name().unwrap().to_str().unwrap();
        // Come il Mac: se il nome c'è già, ne sceglie un altro.
        let dove = (1..).map(|i| self.dove.join(if i == 1 { nome.to_string() } else { format!("{nome} {i}") })).find(|d| d.symlink_metadata().is_err()).unwrap();
        fs::rename(via, &dove)?;
        (self.dopo)(&dove);
        Ok(dove)
    }

    fn rimetti(&self, dove: &Path, via: &Path) -> Result<(), Rifiuto> {
        if let Some(no) = (self.ferma)(dove) {
            return Err(no);
        }
        if via.symlink_metadata().is_ok() {
            return Err(Rifiuto::Occupato);
        }
        Ok(fs::rename(dove, via)?)
    }

    fn elimina(&self, dove: &Path) -> Result<(), Rifiuto> {
        assert_eq!(dove.parent(), Some(self.dove.as_path()), "fuori dal Cestino");
        if let Some(no) = (self.ferma)(dove) {
            return Err(no);
        }
        Ok(if dove.symlink_metadata()?.is_dir() { fs::remove_dir_all(dove) } else { fs::remove_file(dove) }?)
    }

    fn chi(&self, dove: &Path) -> io::Result<Option<IdFile>> {
        chi_c_e(dove)
    }

    fn cerca(&self, id: IdFile, _: &Path) -> Option<PathBuf> {
        fs::read_dir(&self.dove).ok()?.flatten().map(|v| v.path()).find(|v| matches!(chi_c_e(v), Ok(Some(chi)) if chi.e_ancora(id)))
    }
}
