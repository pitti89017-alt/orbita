//! Quello che la finestra sa della pulizia: l'elenco di cosa si può togliere, i file grandi, e cosa succederebbe togliendoli. Qui non si sposta e non si elimina niente.

use orbita_core::{
    Controllo, IdNodo, Vista,
    pulizia::{Adesso, Consiglio, Livello, NientePiano, Piano, Posti, Protetti, Salto, VocePiano, consiglia, grandi, prepara, si_puo_togliere},
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Pulizia {
    /// Quando è stata fatta l'analisi. Torna indietro insieme ai numeri scelti, che valgono solo per lei.
    pub analisi: i64,
    /// L'ha fatta una Orbita che non segnava tutte le date: qualcosa può mancare.
    pub incompleta: bool,
    pub regole: Vec<RegolaVista>,
    /// Dalla più pesante.
    pub voci: Vec<VocePulizia>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegolaVista {
    pub nome: &'static str,
    pub chi: &'static str,
    pub se_tolgo: &'static str,
    pub livello: Livello,
    /// Perché va guardato prima, quando il consiglio è di guardarlo.
    pub dubbio: Option<&'static str>,
    /// Sta dentro un progetto, ed è il progetto a essere fermo.
    pub progetto: bool,
}

#[derive(Debug, Serialize)]
pub struct VocePulizia {
    pub id: u32,
    /// Il posto in `regole`.
    pub regola: usize,
    /// Manca se basta il nome della regola.
    pub nome: Option<String>,
    pub via: String,
    pub peso: u64,
    /// L'ultima cosa cambiata lì dentro.
    pub modificata: i64,
    /// Da quanti giorni non cambia niente, il giorno dell'analisi.
    pub fermo: Option<u32>,
    pub consiglio: Consiglio,
}

/// Da quanti byte un file si mostra tra quelli grandi.
const GRANDE: u64 = 100_000_000;

#[derive(Debug, Serialize)]
pub struct Grandi {
    pub analisi: i64,
    /// Dal più pesante.
    pub voci: Vec<VoceGrande>,
    /// Quanti altri sono in cartelle sincronizzate, e quanto pesano.
    pub sincronizzati: (usize, u64),
}

#[derive(Debug, Serialize)]
pub struct VoceGrande {
    pub id: u32,
    pub nome: String,
    pub via: String,
    pub peso: u64,
    pub modificata: i64,
}

#[derive(Debug, Serialize)]
pub struct Anteprima {
    /// Il numero da rimandare per eseguirla.
    pub piano: u64,
    /// Orbita può guardare nel Cestino? Se no non ci sposta niente.
    pub pronto: bool,
    /// Quanti, tra quelli che si sposterebbero, sono file dell'utente.
    pub tuoi: usize,
    pub voci: Vec<VoceAnteprima>,
}

/// Una voce scelta: com'è nell'anteprima, o com'è andata.
#[derive(Debug, Serialize)]
pub struct VoceAnteprima {
    pub id: u32,
    pub peso: u64,
    /// Lo spazio che torna di sicuro.
    pub libera: u64,
    /// Quello che resta occupato lo stesso.
    pub trattenuti: u64,
    pub salto: Option<Perche>,
    /// Un doppione di cui resta solo una copia in una cartella uguale su più computer.
    #[serde(rename = "soloSincronizzata", skip_serializing_if = "std::ops::Not::not")]
    pub solo_sincronizzata: bool,
}

/// Perché una voce resta dov'è: il nome breve del motore, e l'app da chiudere se è per quello. Il testo lo sceglie la finestra.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Perche {
    pub perche: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

impl From<&Salto> for Perche {
    fn from(s: &Salto) -> Perche {
        let (perche, app) = s.chiave();
        Perche { perche: perche.into(), app: app.map(str::to_string) }
    }
}

/// `installata` dice se c'è un'app con quel nome interno, `None` se il sistema non lo sa.
pub fn elenco(v: &Vista, installata: &dyn Fn(&str) -> Option<bool>) -> Pulizia {
    let a = v.analisi();
    let voci = v.candidati().iter().filter_map(|c| {
        let via = a.disco.da_fuori(&a.albero.via(c.nodo)?);
        Some(VocePulizia { id: c.nodo.0, regola: c.regola, nome: v.regole()[c.regola].titolo(&via), via: via.to_string_lossy().into_owned(), peso: c.peso, modificata: c.modificata, fermo: c.fermo, consiglio: consiglia(v, c, installata) })
    });
    Pulizia {
        analisi: a.quando,
        incompleta: v.senza_date(),
        regole: v.regole().iter().map(|r| RegolaVista { nome: &r.nome, chi: &r.chi, se_tolgo: &r.se_tolgo, livello: r.livello, dubbio: r.dubbio.as_deref(), progetto: r.ovunque.is_some() }).collect(),
        voci: voci.collect(),
    }
}

impl From<&VocePiano> for VoceAnteprima {
    fn from(v: &VocePiano) -> VoceAnteprima {
        let solo_sincronizzata = v.salto.is_none() && v.resta.as_ref().is_some_and(|r| r.sincronizzata);
        VoceAnteprima { id: v.nodo.0, peso: v.peso, libera: v.libera, trattenuti: v.trattenuti, salto: v.salto.as_ref().map(Perche::from), solo_sincronizzata }
    }
}

pub fn elenco_grandi(v: &Vista, posti: &Posti) -> Grandi {
    let a = v.analisi();
    let g = grandi(v, posti, GRANDE);
    let voci = g.file.iter().filter_map(|f| {
        let via = a.disco.da_fuori(&a.albero.via(f.nodo)?);
        Some(VoceGrande { id: f.nodo.0, nome: via.file_name()?.to_string_lossy().into_owned(), via: via.to_string_lossy().into_owned(), peso: f.peso, modificata: f.modificata })
    });
    Grandi { analisi: a.quando, voci: voci.collect(), sincronizzati: (g.sincronizzati, g.peso_sincronizzati) }
}

/// Cosa succederebbe adesso togliendo le voci `scelti`. `None` se è stata annullata.
pub fn anteprima(v: Option<&Vista>, analisi: i64, scelti: &[u32], protetti: &Protetti, adesso: &Adesso, controllo: &Controllo) -> Result<Option<Piano>, String> {
    // I numeri di un'altra analisi indicherebbero altri file.
    let v = v.filter(|v| v.analisi().quando == analisi).ok_or("C’è un’analisi più nuova: riguarda l’elenco e scegli di nuovo.")?;
    let scelti: Vec<_> = scelti.iter().map(|id| IdNodo(*id)).collect();
    match prepara(v, &scelti, protetti, adesso, controllo) {
        Ok(p) => Ok(Some(p)),
        Err(NientePiano::Annullato) => Ok(None),
        Err(NientePiano::NumeroInventato) => Err("Una delle voci scelte non c’è più nell’analisi.".into()),
    }
}

/// Perché la voce `id` non si può eliminare, se non si può. Risponde subito: cosa contiene lo guarda l'anteprima.
pub fn eliminabile(v: Option<&Vista>, analisi: i64, id: u32, protetti: &Protetti) -> Result<Option<Perche>, String> {
    let v = v.filter(|v| v.analisi().quando == analisi).ok_or("C’è un’analisi più nuova.")?;
    si_puo_togliere(v, IdNodo(id), protetti).map(|no| no.as_ref().map(Perche::from)).map_err(|_| "Questa voce non c’è più nell’analisi.".into())
}

/// Il computer di prova del motore: cartelle vere con file veri.
#[cfg(test)]
#[path = "../../crates/core/tests/comune/mod.rs"]
pub(crate) mod comune;

#[cfg(test)]
mod prove {
    use super::{comune::{Banco, GIORNO, MB, adesso, vista}, *};
    use orbita_core::pulizia::{Divieto, Sistema};

    const TRA: i64 = 120;

    fn banco() -> Banco {
        let b = Banco::nuovo(Sistema::Macos);
        b.file("{cache}/Homebrew/x", 3 * MB);
        b.file("{cache}/com.una.app/x", 2 * MB);
        b.file("Progetti/sito/package.json", 5);
        b.file("Progetti/sito/node_modules/a/x", 4 * MB);
        b.file("Documents/tesi.docx", 9 * MB);
        b.file("Library/Application Support/Una/dati", 9 * MB);
        b
    }

    fn ora() -> Adesso<'static> {
        Adesso { quando: adesso() + TRA * GIORNO, aperte: Some(vec![]), ..Adesso::del_sistema() }
    }

    #[test]
    fn i_rossi_non_compaiono_in_pulizia() {
        let b = banco();
        let p = elenco(&vista(&b, TRA), &|_| Some(false));
        let viste: Vec<_> = p.voci.iter().map(|v| (v.nome.as_deref().unwrap_or(p.regole[v.regola].nome), b.nome(v.via.as_ref()), p.regole[v.regola].livello)).collect();
        // Dal più pesante, e niente che sia dell'utente o di un'app.
        assert_eq!(
            viste,
            [
                ("sito/node_modules", "Users/io/Progetti/sito/node_modules".to_string(), Livello::Giallo),
                ("Cache di Homebrew", "Users/io/Library/Caches/Homebrew".to_string(), Livello::Verde),
                ("com.una.app", "Users/io/Library/Caches/com.una.app".to_string(), Livello::Giallo),
            ]
        );
        assert!(p.regole.iter().all(|r| matches!(r.livello, Livello::Verde | Livello::Giallo)));
        assert!(!p.incompleta);
        // Il consiglio arriva alla finestra con i nomi che lei conosce.
        let consigli: Vec<_> = p.voci.iter().map(|v| serde_json::to_string(&v.consiglio).unwrap()).collect();
        assert_eq!(consigli, [r#"{"cosa":"guarda","perche":"dubbio"}"#, r#"{"cosa":"togli","perche":"si-ricrea"}"#, r#"{"cosa":"togli","perche":"senza-app"}"#]);
        assert!(p.voci.iter().all(|v| v.fermo == Some(TRA as u32)));
        assert_eq!(p.voci.iter().map(|v| p.regole[v.regola].progetto).collect::<Vec<_>>(), [true, false, false]);
        assert!(p.regole[p.voci[0].regola].dubbio.is_some_and(|d| d.contains("versioni esatte")));
    }

    #[test]
    fn un_numero_inventato_o_di_un_altra_analisi_si_rifiuta() {
        let b = banco();
        let v = vista(&b, TRA);
        let p = elenco(&v, &|_| None);
        let protetti = Protetti::con(&b.posti, &[]);
        let prova = |analisi, scelti: &[u32]| anteprima(Some(&v), analisi, scelti, &protetti, &ora(), &Controllo::default());
        let primo = p.voci[0].id;
        let buona = prova(p.analisi, &[primo]).unwrap().unwrap();
        assert_eq!((buona.voci.len(), buona.voci[0].nodo.0, &buona.voci[0].salto), (1, primo, &None));
        assert!(prova(p.analisi - 1, &[primo]).is_err());
        assert!(anteprima(None, p.analisi, &[primo], &protetti, &ora(), &Controllo::default()).is_err(), "nessuna analisi in memoria");
        // Numeri mai esistiti, e quelli che nella finestra indicano il disco, un gruppo o un volume.
        for inventato in [9_999_999, 0x8000_0000, 0x8000_0001, 0x8000_0100, u32::MAX] {
            assert!(prova(p.analisi, &[primo, inventato]).is_err(), "{inventato}");
        }
        // Un numero vero che non è nell'elenco passa comunque dai percorsi protetti.
        let tutto = prova(p.analisi, &[0]).unwrap().unwrap();
        assert_eq!(VoceAnteprima::from(&tutto.voci[0]).salto.unwrap().perche, "contiene-protetti");
    }

    #[test]
    fn la_finestra_sa_subito_se_mostrare_il_tasto_elimina() {
        let b = banco();
        let v = vista(&b, TRA);
        let (quando, protetti) = (v.analisi().quando, Protetti::con(&b.posti, &[]));
        let chiedi = |analisi, id| eliminabile(Some(&v), analisi, id, &protetti);
        let di = |nome: &str| (0..v.analisi().albero.nodi() as u32).find(|i| v.analisi().albero.via(IdNodo(*i)).is_some_and(|p| p.ends_with(nome))).unwrap();
        assert_eq!(chiedi(quando, di("tesi.docx")), Ok(None));
        assert_eq!(chiedi(quando, di("sito")), Ok(None));
        assert_eq!(chiedi(quando, di("Una")), Ok(Some(Perche { perche: "vietato".into(), app: None })));
        // I numeri di un'altra analisi, quelli inventati e quelli che nella finestra indicano un gruppo.
        assert!(chiedi(quando - 1, di("sito")).is_err() && eliminabile(None, quando, 0, &protetti).is_err());
        assert!([9_999_999, 0x8000_0000, 0x8000_0001, u32::MAX].iter().all(|i| chiedi(quando, *i).is_err()));
    }

    #[test]
    fn annullare_l_anteprima_non_e_un_errore() {
        let b = banco();
        let v = vista(&b, TRA);
        let p = elenco(&v, &|_| None);
        let c = Controllo::default();
        c.annulla();
        assert!(anteprima(Some(&v), p.analisi, &[p.voci[0].id], &Protetti::con(&b.posti, &[]), &ora(), &c).unwrap().is_none());
    }

    #[test]
    fn la_finestra_riceve_parole_che_conosce() {
        let json = |s: Salto| serde_json::to_string(&Perche::from(&s)).unwrap();
        assert_eq!(json(Salto::AppAperta("Google Chrome".into())), r#"{"perche":"app-aperta","app":"Google Chrome"}"#);
        assert_eq!(json(Salto::SenzaPermesso), r#"{"perche":"senza-permesso"}"#);
        assert_eq!(json(Salto::Vietato(Divieto::Sincronizzato)), r#"{"perche":"sincronizzato"}"#);
        assert_eq!(json(Salto::Vietato(Divieto::Link)), r#"{"perche":"vietato"}"#);
        assert_eq!(json(Salto::Vietato(Divieto::ContieneProtetti)), r#"{"perche":"contiene-protetti"}"#);
    }
}
