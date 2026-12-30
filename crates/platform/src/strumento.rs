//! Quello che si toglie con lo strumento di chi l'ha fatto, e non con il Cestino: non si può rimettere a posto.
//!
//! Le azioni sono un elenco chiuso. L'unica parte che cambia è un identificativo, e si crea solo da un testo che ha esattamente quella forma.

use std::{fmt, str::FromStr};

macro_rules! identificativo {
    ($(#[$doc:meta])* $nome:ident, $forma:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $nome(String);

        impl $nome {
            /// Niente, se anche una sola lettera non è al suo posto.
            pub fn da(testo: &str) -> Option<$nome> {
                let forma: fn(&[u8]) -> bool = $forma;
                forma(testo.as_bytes()).then(|| $nome(testo.into()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

identificativo!(
    /// Di un simulatore o di un sistema simulato: `8A60CD13-E42F-4FE3-BEA7-BBC667E7F131`.
    Uuid,
    |b| b.len() == 36 && b.iter().enumerate().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { *c == b'-' } else { c.is_ascii_hexdigit() })
);
identificativo!(
    /// Di un'immagine: `sha256:` e 64 cifre.
    Sha256,
    |b| b.strip_prefix(b"sha256:").is_some_and(|c| c.len() == 64 && c.iter().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')))
);
identificativo!(
    /// Di un Docker: su un computer può essercene più di uno, e quello che si è visto in uno non si chiede a un altro.
    Motore,
    |b| (1..=100).contains(&b.len()) && b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b':'))
);

/// Tutto quello che Orbita può chiedere a uno strumento.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Azione {
    Simulatore(Uuid),
    SistemaSimulato(Uuid),
    ImmagineDocker(Sha256, Motore),
    CacheDocker(Motore),
}

/// Come sta scritta nel diario.
impl fmt::Display for Azione {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Azione::Simulatore(u) => write!(f, "simulatore:{}", u.as_str()),
            Azione::SistemaSimulato(u) => write!(f, "sistema-simulato:{}", u.as_str()),
            Azione::ImmagineDocker(s, m) => write!(f, "immagine-docker:{}@{}", s.as_str(), m.as_str()),
            Azione::CacheDocker(m) => write!(f, "cache-docker:@{}", m.as_str()),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NonSiCapisce;

impl FromStr for Azione {
    type Err = NonSiCapisce;

    fn from_str(testo: &str) -> Result<Azione, NonSiCapisce> {
        let capisci = || {
            let (cosa, quale) = testo.split_once(':')?;
            let (quale, chi) = quale.split_once('@').map_or((quale, None), |(q, c)| (q, Some(c)));
            Some(match (cosa, quale, chi) {
                ("simulatore", q, None) => Azione::Simulatore(Uuid::da(q)?),
                ("sistema-simulato", q, None) => Azione::SistemaSimulato(Uuid::da(q)?),
                ("immagine-docker", q, Some(c)) => Azione::ImmagineDocker(Sha256::da(q)?, Motore::da(c)?),
                ("cache-docker", "", Some(c)) => Azione::CacheDocker(Motore::da(c)?),
                _ => return None,
            })
        };
        capisci().ok_or(NonSiCapisce)
    }
}

/// Quanto spazio torna, per quello che lo strumento sa davvero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peso {
    Esatto(u64),
    Almeno(u64),
    /// Una parte può tenerla qualcos'altro, e lo strumento non dice quanta.
    AlMassimo(u64),
    NonSiSa,
}

impl Peso {
    /// Il numero da solo, se c'è.
    pub fn byte(self) -> Option<u64> {
        match self {
            Peso::Esatto(p) | Peso::Almeno(p) | Peso::AlMassimo(p) => Some(p),
            Peso::NonSiSa => None,
        }
    }
}

/// Perché una cosa che di solito si può togliere adesso non si può.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nota {
    /// Un simulatore è acceso: toglierlo lo spegnerebbe.
    Acceso,
    /// Un'immagine con più nomi: Docker la toglie solo forzando.
    PiuNomi,
}

/// Una riga: una cosa sola, o tante dello stesso tipo che si vedono e basta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trovata {
    /// Manca se si vede e basta.
    pub azione: Option<Azione>,
    pub nota: Option<Nota>,
    /// L'`id` della sua regola in `regole/strumenti.toml`.
    pub regola: &'static str,
    /// Come la chiama lo strumento. Vuoto se basta il nome della regola.
    pub nome: String,
    /// Quante cose ci sono in questa riga.
    pub quante: u32,
    pub peso: Peso,
    /// Quando è stata fatta o usata l'ultima volta, se lo strumento lo dice. Secondi dal 1970.
    pub quando: Option<i64>,
    /// Com'era quando si è vista, detto dallo strumento. Se cambia non è più la cosa che si è scelta: vedi [`Adesso::CE`].
    pub segno: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lettura {
    /// Su questo computer non c'è.
    NonCe,
    /// C'è, ma è chiuso. Orbita non lo accende.
    Spento,
    /// Non risponde, o risponde qualcosa che non si capisce. Con il motivo, se c'è.
    NonRisponde(String),
    Fatta(Vec<Trovata>),
}

/// Com'è una cosa adesso, un attimo prima o un attimo dopo aver provato a toglierla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adesso {
    /// C'è, e questo è il suo segno: va confrontato con quello di [`Trovata::segno`].
    CE(String),
    /// C'è, ma la sta usando qualcuno.
    InUso,
    NonCePiu,
    NonSiSa,
}

/// Perché lo strumento non l'ha fatto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rifiutata {
    InUso,
    Sparita,
    /// C'è, ma non è più com'era quando si è vista: ha un altro nome, o è stata usata.
    Cambiata,
    Spento,
    /// Non dice com'è la situazione adesso: nel dubbio non si è chiesto niente.
    NonRisponde,
    /// Ha detto di sì, ma la cosa c'è ancora.
    Resta,
    /// Non ha ancora finito, e non si può dire come andrà.
    Lento,
    /// Con le parole dello strumento.
    Altro(String),
}

impl Rifiutata {
    /// Una parola fissa per ogni motivo: la usano il diario e la finestra.
    pub fn chiave(&self) -> &'static str {
        match self {
            Rifiutata::InUso => "in-uso",
            Rifiutata::Sparita => "sparita",
            Rifiutata::Cambiata => "cambiata",
            Rifiutata::Spento => "spento",
            Rifiutata::NonRisponde => "non-risponde",
            Rifiutata::Resta => "resta",
            Rifiutata::Lento => "lento",
            Rifiutata::Altro(_) => "altro",
        }
    }

    /// Le parole dello strumento, se ne ha dette.
    pub fn parole(&self) -> &str {
        if let Rifiutata::Altro(p) = self { p } else { "" }
    }
}

pub trait Strumento: Send + Sync {
    /// Quello che c'è. Non cambia niente. Può metterci qualche secondo.
    fn guarda(&self) -> Lettura;

    /// Com'è adesso una cosa sola.
    fn adesso(&self, azione: &Azione) -> Adesso;

    /// L'unica che cambia qualcosa. Mai forzando.
    fn fai(&self, azione: &Azione) -> Result<(), Rifiutata>;
}
