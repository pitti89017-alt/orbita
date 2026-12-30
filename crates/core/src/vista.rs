//! L'analisi come la vede la finestra: gruppi che si capiscono, pezzi di albero piccoli, numeri al posto dei percorsi.

use crate::{
    Albero, Analisi, Disco, Genere, IdNodo, Lettura, Riga, Ruolo, Totali,
    pulizia::{Candidato, Livello, Posti, Regola, candidati, di_chi_e, regole},
};
use serde::Serialize;
use std::{
    ffi::OsString,
    collections::HashMap,
    io,
    path::{Path, PathBuf},
};

/// I numeri da qui in su non sono nodi dell'albero: prima il disco, poi i gruppi, poi i volumi.
const DISCO: u32 = 0x8000_0000;
const GRUPPI: u32 = DISCO + 1;
const VOLUMI: u32 = DISCO + 0x100;

/// Quante voci si mandano per una cartella: le altre si sommano in una riga sola.
const PRIME: usize = 500;
const STRATI: u32 = 5;
/// Sotto il primo livello si manda solo ciò che pesa almeno un cinquecentesimo della cartella aperta: il resto sulla mappa non si vede.
const PARTE_VISIBILE: u64 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Gruppo {
    Personale,
    Applicazioni,
    AltriUtenti,
    Sistema,
    Altro,
    NonSpiegato,
}

impl Gruppo {
    pub const TUTTI: [Gruppo; 6] = [Gruppo::Personale, Gruppo::Applicazioni, Gruppo::AltriUtenti, Gruppo::Sistema, Gruppo::Altro, Gruppo::NonSpiegato];

    /// Nome interno, uguale per sempre: sta anche nello storico.
    pub fn chiave(self) -> &'static str {
        match self {
            Gruppo::Personale => "personale",
            Gruppo::Applicazioni => "applicazioni",
            Gruppo::AltriUtenti => "altri-utenti",
            Gruppo::Sistema => "sistema",
            Gruppo::Altro => "altro",
            Gruppo::NonSpiegato => "non-spiegato",
        }
    }
}

/// Dove stanno, su questo computer, le cartelle con un significato. I percorsi partono dalla cartella da leggere.
#[derive(Debug, Clone, Default)]
pub struct Luoghi {
    pub personale: Option<PathBuf>,
    /// La cartella che contiene quelle di tutti gli utenti.
    pub utenti: Option<PathBuf>,
    pub applicazioni: Vec<PathBuf>,
    pub sistema: Vec<PathBuf>,
    /// Da dove partono le regole di pulizia. Questi sono i percorsi veri, non quelli dalla cartella da leggere.
    pub posti: Posti,
}

impl Luoghi {
    /// Li chiede al sistema: nessun percorso è scritto a mano.
    pub fn del_sistema(disco: &Disco) -> io::Result<Luoghi> {
        #[cfg(target_os = "macos")]
        let (applicazioni, sistema) = (orbita_platform_macos::cartelle_delle_app(), Vec::<PathBuf>::new());
        #[cfg(windows)]
        let (applicazioni, sistema) = orbita_platform_windows::cartelle_note()?;
        #[cfg(not(any(target_os = "macos", windows)))]
        let (applicazioni, sistema): (Vec<PathBuf>, Vec<PathBuf>) = Default::default();

        let casa = std::env::home_dir();
        // Se la cartella personale è attaccata alla radice, sopra non ci sono altri utenti.
        let utenti = casa.as_deref().and_then(Path::parent).filter(|p| p.parent().is_some());
        Ok(Luoghi {
            personale: casa.as_deref().map(|p| disco.da_dentro(p)),
            utenti: utenti.map(|p| disco.da_dentro(p)),
            applicazioni: applicazioni.iter().map(|p| disco.da_dentro(p)).collect(),
            sistema: sistema.iter().map(|p| disco.da_dentro(p)).collect(),
            // Senza, l'analisi si vede lo stesso e la pulizia non propone niente.
            posti: Posti::del_sistema().unwrap_or_default(),
        })
    }

    pub(crate) fn elenco(&self) -> impl Iterator<Item = (&Path, Gruppo)> {
        let personale = self.personale.iter().map(|p| (p, Gruppo::Personale));
        let utenti = self.utenti.iter().map(|p| (p, Gruppo::AltriUtenti));
        let applicazioni = self.applicazioni.iter().map(|p| (p, Gruppo::Applicazioni));
        let sistema = self.sistema.iter().map(|p| (p, Gruppo::Sistema));
        personale.chain(utenti).chain(applicazioni).chain(sistema).map(|(p, g)| (p.as_path(), g))
    }
}

/// Una voce per la finestra. I campi che non hanno senso per quel genere restano a zero.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoceVista {
    /// Per chiederne il contenuto. Manca se non si può aprire né indicare.
    pub id: Option<u32>,
    pub genere: &'static str,
    /// Nome interno del gruppo: il testo da mostrare lo sceglie la finestra.
    pub chiave: Option<&'static str>,
    pub nome: String,
    /// Byte occupati sul disco.
    pub peso: u64,
    pub logica: u64,
    pub condivisa: u64,
    pub file: u64,
    pub cartelle: u64,
    pub solo_cloud: u64,
    pub modificata: Option<i64>,
    pub lettura: Option<&'static str>,
    /// Manca se dentro ci sono voci di livello diverso.
    pub livello: Option<Livello>,
    /// Byte che si ricreano da soli, tra quelli che pesa.
    pub verdi: u64,
    /// Byte da controllare uno per uno.
    pub gialli: u64,
    /// Quante voci riassume, se ne riassume.
    pub elementi: u64,
    pub ha_figli: bool,
    pub figli: Vec<VoceVista>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Passo {
    pub id: u32,
    pub chiave: Option<&'static str>,
    pub nome: String,
}

/// Una cartella aperta: la strada dal disco fin lì, e quello che c'è dentro.
#[derive(Debug, Clone, Serialize)]
pub struct Ramo {
    pub strada: Vec<Passo>,
    pub nodo: VoceVista,
}

#[derive(Debug, Clone, Copy)]
enum Pezzo {
    Nodo(IdNodo),
    Volume(usize),
}

#[derive(Debug)]
struct Pieno {
    quale: Gruppo,
    /// Il gruppo è esattamente questa cartella: si apre direttamente.
    solo: Option<IdNodo>,
    pezzi: Vec<Pezzo>,
    peso: u64,
}

pub struct Vista {
    analisi: Analisi,
    /// Dal più pesante.
    gruppi: Vec<Pieno>,
    /// Per ogni nodo che sta direttamente in un gruppo, quale.
    di_chi: HashMap<u32, usize>,
    regole: &'static [Regola],
    candidati: Vec<Candidato>,
    livelli: HashMap<IdNodo, Livello>,
    /// Per ogni cartella che contiene candidati, quanto pesano quelli verdi e quelli gialli.
    accesi: HashMap<IdNodo, (u64, u64)>,
    casa: Option<IdNodo>,
}

impl Vista {
    pub fn nuova(analisi: Analisi, luoghi: &Luoghi) -> Vista {
        Self::con_regole(analisi, luoghi, regole())
    }

    pub fn con_regole(analisi: Analisi, luoghi: &Luoghi, regole: &'static [Regola]) -> Vista {
        let a = &analisi.albero;
        let radice = a.nodo(a.radice()).map(|n| PathBuf::from(&n.nome)).unwrap_or_default();
        let trova = |p: &Path| p.strip_prefix(&radice).ok().and_then(|p| a.trova(p)).filter(|id| *id != a.radice());
        let segnati: HashMap<u32, Gruppo> = luoghi.elenco().filter_map(|(p, g)| Some((trova(p)?.0, g))).collect();
        // Le cartelle che ne contengono una segnata si aprono, così nessuna si conta in due gruppi.
        let mut da_aprire = std::collections::HashSet::new();
        for id in segnati.keys() {
            let mut su = a.nodo(IdNodo(*id)).and_then(|n| n.su);
            while let Some(s) = su {
                da_aprire.insert(s.0);
                su = a.nodo(s).and_then(|n| n.su);
            }
        }

        let mut pezzi: HashMap<Gruppo, Vec<Pezzo>> = HashMap::new();
        let mut da_vedere = vec![(a.radice(), Gruppo::Altro)];
        while let Some((id, di)) = da_vedere.pop() {
            let mio = segnati.get(&id.0).copied().unwrap_or(di);
            if id == a.radice() || da_aprire.contains(&id.0) || mio == Gruppo::AltriUtenti && segnati.contains_key(&id.0) {
                da_vedere.extend(a.figli(id).map(|f| (f, mio)));
            } else {
                pezzi.entry(mio).or_default().push(Pezzo::Nodo(id));
            }
        }
        let volumi = analisi.disco.volumi().iter().enumerate().filter(|(_, v)| v.ruolo != Ruolo::Dati);
        pezzi.entry(Gruppo::Sistema).or_default().extend(volumi.map(|(i, _)| Pezzo::Volume(i)));

        let peso_di = |p: &Pezzo| match *p {
            Pezzo::Nodo(id) => a.nodo(id).map_or(0, |n| n.totali.occupata),
            Pezzo::Volume(i) => analisi.disco.volumi()[i].usati,
        };
        let mut gruppi: Vec<Pieno> = pezzi
            .into_iter()
            .filter(|(_, p)| !p.is_empty())
            .map(|(quale, mut pezzi)| {
                pezzi.sort_by_key(|p| std::cmp::Reverse(peso_di(p)));
                let solo = match pezzi[..] {
                    [Pezzo::Nodo(id)] if matches!(quale, Gruppo::Personale | Gruppo::Applicazioni) => Some(id),
                    _ => None,
                };
                Pieno { quale, solo, peso: pezzi.iter().map(peso_di).sum(), pezzi }
            })
            .collect();
        if analisi.conto.non_spiegato() > 0 {
            gruppi.push(Pieno { quale: Gruppo::NonSpiegato, solo: None, pezzi: Vec::new(), peso: analisi.conto.non_spiegato() });
        }
        gruppi.sort_by_key(|g| (std::cmp::Reverse(g.peso), g.quale));
        let di_chi = gruppi
            .iter()
            .enumerate()
            .flat_map(|(i, g)| g.pezzi.iter().filter_map(move |p| if let Pezzo::Nodo(id) = p { Some((id.0, i)) } else { None }))
            .collect();
        let casa = luoghi.personale.as_deref().and_then(trova);
        let candidati = candidati(a, &analisi.disco, &luoghi.posti, regole, analisi.quando);
        let mut accesi: HashMap<IdNodo, (u64, u64)> = HashMap::new();
        for c in &candidati {
            for su in std::iter::successors(Some(c.nodo), |i| a.nodo(*i)?.su) {
                let (verdi, gialli) = accesi.entry(su).or_default();
                *(if c.livello == Livello::Verde { verdi } else { gialli }) += c.peso;
            }
        }
        let livelli = candidati.iter().map(|c| (c.nodo, c.livello)).collect();
        Vista { analisi, gruppi, di_chi, regole, candidati, livelli, accesi, casa }
    }

    /// Cosa si può proporre di togliere, dal più pesante.
    pub fn candidati(&self) -> &[Candidato] {
        &self.candidati
    }

    /// Le regole con cui sono stati trovati.
    pub fn regole(&self) -> &'static [Regola] {
        self.regole
    }

    /// L'ha fatta una Orbita di prima della 0.2.0: non si sa quando sono cambiati i file piccoli, e le regole che lo chiedono non trovano niente.
    pub fn senza_date(&self) -> bool {
        let mut piccoli = self.analisi.albero.tutti().iter().filter(|n| n.genere == Genere::AltriFile).peekable();
        piccoli.peek().is_some() && piccoli.all(|n| n.modificata == 0)
    }

    /// Il livello di un nodo, e se sta dentro a un candidato.
    fn livello(&self, id: IdNodo) -> (Option<Livello>, bool) {
        let a = &self.analisi.albero;
        let nome = |i: Option<IdNodo>| i.and_then(|i| a.nodo(i)).map(|n| n.nome.to_string_lossy());
        let (mut primo, mut secondo) = (None, None);
        for i in std::iter::successors(Some(id), |i| a.nodo(*i)?.su) {
            if let Some(l) = self.livelli.get(&i) {
                return (Some(*l), true);
            }
            if Some(i) == self.casa {
                let di_chi = nome(primo).map(|p| di_chi_e(&p, nome(secondo).as_deref()));
                return (di_chi.filter(|_| !self.accesi.contains_key(&id)), false);
            }
            (primo, secondo) = (Some(i), primo);
        }
        let contiene_casa = std::iter::successors(self.casa, |i| a.nodo(*i)?.su).any(|i| i == id);
        ((!contiene_casa && !self.accesi.contains_key(&id)).then_some(Livello::Bloccato), false)
    }

    pub fn analisi(&self) -> &Analisi {
        &self.analisi
    }

    /// Il numero del disco intero, da cui cominciare.
    pub fn radice(&self) -> u32 {
        DISCO
    }

    /// Il peso di ogni gruppo, per lo storico.
    pub fn pesi(&self) -> Vec<(String, u64)> {
        self.gruppi.iter().map(|g| (g.quale.chiave().into(), g.peso)).collect()
    }

    pub fn lette_male(&self) -> LetteMale {
        let a = &self.analisi.albero;
        // Si sale finché si trova una voce che sta direttamente in un gruppo.
        let di = |id: IdNodo| std::iter::successors(Some(id), |i| a.nodo(*i)?.su).find_map(|i| self.di_chi.get(&i.0)).map(|i| self.gruppi[*i].quale);
        let protette = a.tutti().iter().zip(0..).filter(|(n, _)| n.lettura == Lettura::Protetta);
        let protette_personali = protette.filter(|(_, i)| di(IdNodo(*i)) == Some(Gruppo::Personale)).count() as u64;
        LetteMale { protette_personali, ..a.lette_male() }
    }

    /// Il contenuto di una voce, fino a `strati` livelli. `None` se il numero non esiste.
    pub fn ramo(&self, id: u32, strati: u32) -> Option<Ramo> {
        let mut nodo = self.voce(id)?;
        let soglia = (nodo.peso / PARTE_VISIBILE).max(1);
        self.riempi(&mut nodo, strati.clamp(1, STRATI), soglia, true);
        Some(Ramo { strada: self.strada(id)?, nodo })
    }

    /// Una cartella dai nomi che ha sotto la radice: il numero per aprirla, se c'è ancora, e dove si trova, a partire
    /// dalla cartella personale quando è lì dentro. Senza nomi è il disco intero, che non ha un percorso.
    pub fn cartella(&self, nomi: &[OsString]) -> (Option<u32>, String) {
        if nomi.is_empty() {
            return (Some(DISCO), String::new());
        }
        let a = &self.analisi;
        let dentro: PathBuf = nomi.iter().collect();
        let id = a.albero.trova(&dentro).map(|i| i.0);
        let radice = a.albero.via(a.albero.radice()).unwrap_or_default();
        let via = a.disco.da_fuori(&radice.join(&dentro));
        let casa = self.casa.and_then(|c| a.albero.via(c)).map(|c| a.disco.da_fuori(&c));
        let via = match casa.and_then(|c| via.strip_prefix(c).ok().map(Path::to_path_buf)) {
            Some(sotto) if sotto.as_os_str().is_empty() => "Cartella personale".into(),
            Some(sotto) => sotto.to_string_lossy().into_owned(),
            None => via.to_string_lossy().into_owned(),
        };
        (id, via)
    }

    /// Il percorso di una voce, come lo conosce chi usa il computer.
    pub fn via(&self, id: u32) -> Option<String> {
        let via = match id.checked_sub(VOLUMI) {
            Some(i) => self.analisi.disco.volumi().get(i as usize).filter(|v| v.ruolo != Ruolo::Dati)?.punto.clone(),
            None => self.analisi.disco.da_fuori(&self.analisi.albero.via(IdNodo(id))?),
        };
        Some(via.to_string_lossy().into_owned())
    }

    fn gruppo(&self, id: u32) -> Option<&Pieno> {
        self.gruppi.get(id.checked_sub(GRUPPI)? as usize)
    }

    /// I numeri di quello che c'è dentro, dal più pesante.
    fn figli(&self, id: u32) -> Vec<u32> {
        if id == DISCO {
            return self.gruppi.iter().enumerate().map(|(i, g)| g.solo.map_or(GRUPPI + i as u32, |n| n.0)).collect();
        }
        match self.gruppo(id) {
            Some(g) => g.pezzi.iter().map(|p| if let Pezzo::Nodo(n) = p { n.0 } else if let Pezzo::Volume(i) = p { VOLUMI + *i as u32 } else { DISCO }).collect(),
            None => self.analisi.albero.figli(IdNodo(id)).map(|f| f.0).collect(),
        }
    }

    /// La voce senza il suo contenuto.
    fn voce(&self, id: u32) -> Option<VoceVista> {
        let a = &self.analisi;
        if id == DISCO {
            let t = a.albero.nodo(a.albero.radice())?.totali;
            let nome = a.disco.volumi()[0].nome.clone();
            return Some(VoceVista { peso: a.conto.usati.max(a.conto.righe.iter().map(|r| r.1).sum()), ..con_totali(id, "disco", Some("disco"), nome, &t, true) }.accesa(self.accesi.get(&a.albero.radice())));
        }
        if let Some(i) = id.checked_sub(VOLUMI) {
            let v = a.disco.volumi().get(i as usize).filter(|v| v.ruolo != Ruolo::Dati)?;
            return Some(VoceVista { id: Some(id), genere: "volume", livello: Some(Livello::Bloccato), nome: v.nome.clone(), peso: v.usati, ..Default::default() });
        }
        if let Some(g) = self.gruppo(id) {
            let mut t = Totali::default();
            g.pezzi.iter().filter_map(|p| if let Pezzo::Nodo(n) = p { a.albero.nodo(*n) } else { None }).for_each(|n| t.somma(&n.totali));
            let genere = if g.quale == Gruppo::NonSpiegato { "non-spiegato" } else { "gruppo" };
            let accesi = g.pezzi.iter().filter_map(|p| if let Pezzo::Nodo(n) = p { self.accesi.get(n) } else { None }).fold((0, 0), |s, a| (s.0 + a.0, s.1 + a.1));
            return Some(VoceVista { peso: g.peso, ..con_totali(id, genere, Some(g.quale.chiave()), String::new(), &t, !g.pezzi.is_empty()) }.accesa(Some(&accesi)));
        }
        let n = a.albero.nodo(IdNodo(id))?;
        let genere = match n.genere {
            Genere::Cartella => "cartella",
            Genere::File => "file",
            Genere::AltriFile => "altri-file",
        };
        let chiave = self.di_chi.get(&id).map(|i| &self.gruppi[*i]).filter(|g| g.solo == Some(IdNodo(id))).map(|g| g.quale.chiave());
        let nome = n.nome.to_string_lossy().into_owned();
        let (livello, dentro) = self.livello(IdNodo(id));
        let tutta = if livello == Some(Livello::Verde) { (n.totali.occupata, 0) } else { (0, n.totali.occupata) };
        let accesi = if dentro { Some(&tutta) } else { self.accesi.get(&IdNodo(id)) };
        let voce = VoceVista {
            livello,
            modificata: (n.genere != Genere::AltriFile).then_some(n.modificata),
            lettura: Some(match n.lettura {
                Lettura::Completa => "completa",
                Lettura::InParte => "in-parte",
                Lettura::Chiusa => "chiusa",
                Lettura::Protetta => "protetta",
                Lettura::SoloCloud => "solo-cloud",
            }),
            elementi: if n.genere == Genere::AltriFile { n.totali.file } else { 0 },
            ..con_totali(id, genere, chiave, nome, &n.totali, a.albero.figli(IdNodo(id)).len() > 0)
        };
        Some(voce.accesa(accesi))
    }

    fn riempi(&self, v: &mut VoceVista, strati: u32, soglia: u64, aperta: bool) {
        let Some(id) = v.id.filter(|_| v.ha_figli) else { return };
        let tutti = self.figli(id);
        // I primi si mandano comunque nella cartella aperta: l'elenco mostra anche ciò che pesa poco.
        let mandati = tutti.iter().take(PRIME).filter_map(|f| self.voce(*f)).take_while(|f| aperta || f.peso >= soglia);
        v.figli = mandati.collect();
        if strati > 1 {
            v.figli.iter_mut().for_each(|f| self.riempi(f, strati - 1, soglia, false));
        }
        if aperta && tutti.len() > PRIME {
            let resto: Vec<_> = tutti[PRIME..].iter().filter_map(|f| self.voce(*f)).collect();
            let somma = |che: fn(&VoceVista) -> u64| resto.iter().map(che).sum();
            v.figli.push(VoceVista {
                genere: "altri-elementi",
                elementi: resto.len() as u64,
                peso: somma(|f| f.peso),
                logica: somma(|f| f.logica),
                condivisa: somma(|f| f.condivisa),
                file: somma(|f| f.file),
                cartelle: somma(|f| f.cartelle),
                solo_cloud: somma(|f| f.solo_cloud),
                verdi: somma(|f| f.verdi),
                gialli: somma(|f| f.gialli),
                ..Default::default()
            });
        }
    }

    fn strada(&self, id: u32) -> Option<Vec<Passo>> {
        let passo = |id: u32| self.voce(id).map(|v| Passo { id, chiave: v.chiave, nome: v.nome });
        let mut strada = Vec::new();
        let mut qui = Some(id).filter(|i| *i < DISCO);
        if id >= VOLUMI {
            strada.push(passo(id)?);
            strada.extend(self.gruppi.iter().position(|g| g.quale == Gruppo::Sistema).and_then(|i| passo(GRUPPI + i as u32)));
        } else if id >= GRUPPI {
            strada.push(passo(id)?);
        }
        while let Some(i) = qui {
            strada.push(passo(i)?);
            qui = match self.di_chi.get(&i) {
                Some(g) => {
                    if self.gruppi[*g].solo.is_none() {
                        strada.extend(passo(GRUPPI + *g as u32));
                    }
                    None
                }
                None => self.analisi.albero.nodo(IdNodo(i))?.su.filter(|s| *s != self.analisi.albero.radice()).map(|s| s.0),
            };
        }
        strada.push(passo(DISCO)?);
        strada.reverse();
        Some(strada)
    }
}

impl VoceVista {
    fn accesa(self, accesi: Option<&(u64, u64)>) -> VoceVista {
        let (verdi, gialli) = accesi.copied().unwrap_or_default();
        VoceVista { verdi, gialli, ..self }
    }
}

fn con_totali(id: u32, genere: &'static str, chiave: Option<&'static str>, nome: String, t: &Totali, ha_figli: bool) -> VoceVista {
    VoceVista {
        id: Some(id),
        genere,
        chiave,
        nome,
        peso: t.occupata,
        logica: t.logica,
        condivisa: t.condivisa,
        file: t.file,
        cartelle: t.cartelle,
        solo_cloud: t.solo_cloud,
        ha_figli,
        ..Default::default()
    }
}

/// Quante cartelle non si sono lette, divise per motivo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LetteMale {
    pub chiuse: u64,
    pub in_parte: u64,
    pub protette: u64,
    /// Quelle protette nella cartella personale. Con l'«Accesso completo al disco» si aprono, mentre alcune
    /// di sistema restano chiuse comunque: se qui c'è zero, il permesso c'è già.
    pub protette_personali: u64,
}

impl Albero {
    fn lette_male(&self) -> LetteMale {
        let mut l = LetteMale::default();
        for n in self.tutti() {
            match n.lettura {
                Lettura::Chiusa => l.chiuse += 1,
                Lettura::InParte => l.in_parte += 1,
                Lettura::Protetta => l.protette += 1,
                Lettura::Completa | Lettura::SoloCloud => {}
            }
        }
        l
    }

    /// Una cartella dal suo percorso vero, quello che vede l'utente.
    pub(crate) fn trova_vera(&self, disco: &Disco, via: &Path) -> Option<IdNodo> {
        let radice = &self.nodo(self.radice())?.nome;
        self.trova(disco.da_dentro(via).strip_prefix(Path::new(radice)).ok()?)
    }

    /// Una cartella dal suo percorso, a partire dalla radice. Mac e Windows non distinguono maiuscole e minuscole.
    pub(crate) fn trova(&self, dentro: &Path) -> Option<IdNodo> {
        dentro.components().try_fold(self.radice(), |su, c| self.figli(su).find(|f| self.nodo(*f).is_some_and(|n| n.nome.eq_ignore_ascii_case(c.as_os_str()))))
    }
}

/// Le righe del conto per la finestra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContoVista {
    pub usati: u64,
    pub file: u64,
    pub sistema: u64,
    pub servizio: u64,
    pub scarto: i64,
    pub cambiato: i64,
    pub istantanee: Option<u32>,
    pub liberabili: Option<u64>,
}

impl From<&crate::Conto> for ContoVista {
    fn from(c: &crate::Conto) -> Self {
        let riga = |quale| c.righe.iter().find(|r| r.0 == quale).map_or(0, |r| r.1);
        ContoVista {
            usati: c.usati,
            file: riga(Riga::File),
            sistema: riga(Riga::Sistema),
            servizio: riga(Riga::Servizio),
            scarto: c.scarto,
            cambiato: c.cambiato,
            istantanee: c.dettagli.istantanee,
            liberabili: c.dettagli.liberabili,
        }
    }
}
