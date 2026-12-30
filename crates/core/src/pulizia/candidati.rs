//! Le regole confrontate con l'analisi: cosa si può proporre di togliere. È una proposta: prima di toccare qualcosa si riguarda il disco.

use super::{Livello, Posti, Regola, protetti::Nomi, regole::posto};
use crate::{Albero, Disco, FILE_DA_SOLO, Genere, IdNodo, Lettura};
use std::{
    cell::RefCell,
    cmp::Reverse,
    collections::{HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
};

pub(super) const GIORNO: i64 = 86_400;
/// Questa cartella non si apre mai: quelle che contiene sono pacchetti, non progetti, e nessuno le tocca nemmeno mentre ci si lavora.
const PACCHETTI: &str = "node_modules";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidato {
    pub nodo: IdNodo,
    /// Il posto della regola nell'elenco dato.
    pub regola: usize,
    pub livello: Livello,
    /// Byte occupati.
    pub peso: u64,
    /// L'ultima volta che è cambiato qualcosa lì dentro, in secondi dal 1970.
    pub modificata: i64,
    /// Da quanti giorni lì dentro, o nel progetto, non cambia niente. `None` se l'analisi non ha potuto guardare tutto.
    pub fermo: Option<u32>,
}

/// Dal più pesante. Nessuno sta dentro a un altro, e niente è sotto il megabyte.
///
/// `adesso` è il momento dell'analisi: da quanto una cartella è ferma si conta fino a lì.
pub fn candidati(a: &Albero, disco: &Disco, posti: &Posti, regole: &[Regola], adesso: i64) -> Vec<Candidato> {
    let c = Cerca { a, disco, posti, regole, nomi: Nomi::nuovi(posti), recenti: recenti(a), adesso, viste: RefCell::default() };
    let mut trovati = c.nei_posti();
    c.nei_progetti(&mut trovati);

    // Una regola generica cede il posto anche se quella precisa, lì sotto, poi non propone niente.
    let generica = |t: &(IdNodo, usize)| regole[t.1].generica;
    let precisi: HashSet<IdNodo> = trovati.iter().filter(|t| !generica(t)).flat_map(|t| c.in_su(t.0)).collect();
    trovati.retain(|t| !(generica(t) && precisi.contains(&t.0)));

    let mut scelti: HashMap<IdNodo, usize> = HashMap::new();
    for (nodo, r) in trovati.into_iter().filter(|(n, r)| c.vale(*n, &regole[*r])) {
        let tenuta = scelti.entry(nodo).or_insert(r);
        if regole[r].livello > regole[*tenuta].livello {
            *tenuta = r;
        }
    }
    let mut candidati: Vec<_> = scelti
        .iter()
        // Vince la cartella più esterna.
        .filter(|(nodo, _)| c.in_su(**nodo).skip(1).all(|su| !scelti.contains_key(&su)))
        .filter_map(|(nodo, r)| {
            let n = a.nodo(*nodo)?;
            let modificata = Some(c.recenti[nodo.0 as usize]).filter(|m| *m != NON_SI_SA).unwrap_or(n.modificata);
            Some(Candidato { nodo: *nodo, regola: *r, livello: regole[*r].livello, peso: n.totali.occupata, modificata, fermo: c.fermo(*nodo, &regole[*r]) })
        })
        .collect();
    candidati.sort_unstable_by_key(|c| (Reverse(c.peso), c.nodo.0));
    candidati
}

pub(super) const NON_SI_SA: i64 = i64::MAX;

/// Per ogni nodo, l'ultima modifica di tutto quello che contiene. Dove l'analisi non ha potuto guardare non si sa.
pub(super) fn recenti(a: &Albero) -> Vec<i64> {
    let mut r: Vec<i64> = a
        .tutti()
        .iter()
        .map(|n| match (n.genere, n.lettura) {
            // Le analisi fatte prima della 0.2.0 non dicevano la data dei file piccoli.
            (Genere::AltriFile, _) if n.modificata == 0 => NON_SI_SA,
            (_, Lettura::InParte | Lettura::Chiusa | Lettura::Protetta) => NON_SI_SA,
            _ => n.modificata,
        })
        .collect();
    // Ogni nodo viene dopo la sua cartella: basta una passata dal fondo.
    for (i, n) in a.tutti().iter().enumerate().rev() {
        if let Some(su) = n.su {
            r[su.0 as usize] = r[su.0 as usize].max(r[i]);
        }
    }
    r
}

struct Cerca<'a> {
    a: &'a Albero,
    disco: &'a Disco,
    posti: &'a Posti,
    regole: &'a [Regola],
    nomi: Nomi,
    recenti: Vec<i64>,
    adesso: i64,
    /// Le cartelle già guardate per sapere se sono sincronizzate.
    viste: RefCell<HashMap<PathBuf, bool>>,
}

impl Cerca<'_> {
    /// Il nodo e tutte le cartelle che lo contengono.
    fn in_su(&self, da: IdNodo) -> impl Iterator<Item = IdNodo> {
        std::iter::successors(Some(da), |i| self.a.nodo(*i)?.su)
    }

    fn nodo_di(&self, via: &Path) -> Option<IdNodo> {
        self.a.trova_vera(self.disco, via)
    }

    fn si_chiama(&self, id: IdNodo, nome: &str) -> bool {
        self.a.nodo(id).is_some_and(|n| n.genere != Genere::AltriFile && n.nome.eq_ignore_ascii_case(nome))
    }

    /// Le regole che dicono dove guardare.
    fn nei_posti(&self) -> Vec<(IdNodo, usize)> {
        let mut trovati = Vec::new();
        for (i, r) in self.regole.iter().enumerate() {
            for (base, nomi) in r.dove.iter().filter_map(|via| posto(via)) {
                let mut qui: Vec<IdNodo> = self.posti.base(base).and_then(|via| self.nodo_di(via)).into_iter().collect();
                for nome in nomi {
                    let figli = qui.iter().flat_map(|q| self.a.figli(*q));
                    qui = match nome {
                        "*" => figli.collect(),
                        _ => figli.filter(|f| self.si_chiama(*f, nome)).collect(),
                    };
                }
                trovati.extend(qui.into_iter().map(|n| (n, i)));
            }
        }
        trovati
    }

    /// Le regole che cercano una cartella nei progetti dell'utente, ovunque siano nella cartella personale.
    fn nei_progetti(&self, trovati: &mut Vec<(IdNodo, usize)>) {
        let cercate: Vec<(usize, &str)> = self.regole.iter().enumerate().filter_map(|(i, r)| Some((i, r.ovunque.as_deref()?))).collect();
        let Some(casa) = self.posti.base(super::posti::Base::Personale).and_then(|via| self.nodo_di(via)).filter(|_| !cercate.is_empty()) else { return };
        let mut da_vedere = vec![casa];
        while let Some(qui) = da_vedere.pop() {
            for f in self.a.figli(qui) {
                let Some(n) = self.a.nodo(f).filter(|n| n.genere == Genere::Cartella) else { continue };
                // Library e AppData sono delle app: lì i progetti dell'utente non ci sono.
                if qui == casa && ["library", "appdata"].iter().any(|c| n.nome.eq_ignore_ascii_case(c)) {
                    continue;
                }
                let trovata = cercate.iter().find(|(i, nome)| n.nome.eq_ignore_ascii_case(nome) && self.e_un_progetto(f, &self.regole[*i]));
                if let Some((i, _)) = trovata {
                    trovati.push((f, *i));
                } else if !n.nome.as_encoded_bytes().starts_with(b".") && !n.nome.eq_ignore_ascii_case(PACCHETTI) {
                    da_vedere.push(f);
                }
            }
        }
    }

    /// Un progetto di chi usa il computer, e solo su questo computer.
    fn e_un_progetto(&self, id: IdNodo, r: &Regola) -> bool {
        self.a.via(id).map(|v| self.disco.da_fuori(&v)).is_some_and(|via| ha_la_prova(&via, r) && !self.nomi.sincronizzata(&via, &mut self.viste.borrow_mut()).unwrap_or(false))
    }

    /// L'ultimo cambiamento. Di una cartella dentro un progetto conta quando si è lavorato al progetto.
    fn ultima(&self, id: IdNodo, r: &Regola) -> i64 {
        let guardato = self.a.nodo(id).and_then(|n| n.su).filter(|_| r.ovunque.is_some()).unwrap_or(id);
        self.recenti[guardato.0 as usize]
    }

    fn fermo(&self, id: IdNodo, r: &Regola) -> Option<u32> {
        Some(self.ultima(id, r)).filter(|u| *u != NON_SI_SA).map(|u| u32::try_from((self.adesso - u).max(0) / GIORNO).unwrap_or(u32::MAX))
    }

    /// Le altre condizioni della regola, e il motore deve essere d'accordo.
    fn vale(&self, id: IdNodo, r: &Regola) -> bool {
        let Some(n) = self.a.nodo(id).filter(|n| n.genere != Genere::AltriFile && n.lettura != Lettura::SoloCloud) else { return false };
        let fermo = r.fermo_da_giorni.is_none_or(|g| self.ultima(id, r) <= self.adesso - i64::from(g) * GIORNO);
        n.totali.occupata >= FILE_DA_SOLO
            && fermo
            && !r.lascia(&n.nome.to_string_lossy())
            && self.a.via(id).map(|v| self.disco.da_fuori(&v)).is_some_and(|via| self.nomi.una_regola_puo(&via) && !impedita(&via, r))
    }
}

/// Lì dentro c'è quello per cui la regola non vale? Se non si riesce a guardare si fa come se ci fosse.
fn impedita(via: &Path, r: &Regola) -> bool {
    r.senza.as_ref().is_some_and(|f| !fs::symlink_metadata(via.join(f)).is_err_and(|e| e.kind() == io::ErrorKind::NotFound))
}

/// Il nome da solo non basta: serve il file che prova da dove viene. È piccolo, quindi non è nell'analisi e si guarda sul disco.
pub(super) fn ha_la_prova(via: &Path, r: &Regola) -> bool {
    let c_e = |f: &Path| fs::symlink_metadata(f).is_ok_and(|m| m.is_file());
    !impedita(via, r) && r.accanto.as_ref().is_none_or(|f| via.parent().is_some_and(|su| c_e(&su.join(f)))) && r.dentro.as_ref().is_none_or(|f| c_e(&via.join(f)))
}

#[cfg(all(test, unix))]
mod prove {
    use super::*;

    #[test]
    fn se_non_si_puo_guardare_la_regola_non_vale() {
        let r = Regola { senza: Some("links".into()), ..crate::pulizia::tutte_le_regole().regole[0].clone() };
        let d = tempfile::tempdir().unwrap();
        assert!(!impedita(d.path(), &r), "non c’è: la regola vale");
        // Chiedere di un nome dentro a un file è un errore diverso da «non c’è»: nel dubbio non si propone.
        let file = d.path().join("x");
        fs::write(&file, "x").unwrap();
        assert!(impedita(&file, &r));
    }
}
