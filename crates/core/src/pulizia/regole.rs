//! Le regole: cosa si ricrea da solo, dove sta e chi lo dice. Sono compilate dentro l'app, così nessuno le può cambiare.

use super::posti::Base;
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::OnceLock};

const FILE: &[(&str, &str)] = &[
    ("comune.toml", include_str!("../../../../regole/comune.toml")),
    ("macos.toml", include_str!("../../../../regole/macos.toml")),
    ("windows.toml", include_str!("../../../../regole/windows.toml")),
    ("sviluppo.toml", include_str!("../../../../regole/sviluppo.toml")),
];

/// Dal più tranquillo al più delicato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Livello {
    /// Si ricrea da solo: si può scegliere in blocco.
    Verde,
    /// Si sceglie uno per uno.
    Giallo,
    /// Un file dell'utente: mai scelto da Orbita.
    Rosso,
    /// Non si elimina.
    Bloccato,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sistema {
    Tutti,
    Macos,
    Windows,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regola {
    /// Uguale per sempre: sta anche nel registro.
    pub id: String,
    pub versione: u32,
    pub sistema: Sistema,
    pub livello: Livello,
    pub nome: String,
    pub chi: String,
    /// Posti precisi: «{cache}/Google/Chrome/*/Cache».
    #[serde(default)]
    pub dove: Vec<String>,
    /// In alternativa, il nome di una cartella da cercare nei progetti dell'utente.
    pub ovunque: Option<String>,
    pub se_tolgo: String,
    /// I programmi che la usano: con uno di questi aperto si salta. Su Mac il nome interno, su Windows quello del file.
    #[serde(default)]
    pub app: Vec<String>,
    pub fonte: String,
    /// Vale solo se lì dentro, o nel progetto, non cambia niente da tanti giorni.
    pub fermo_da_giorni: Option<u32>,
    /// Un file che deve esserci accanto.
    pub accanto: Option<String>,
    /// Un file che deve esserci dentro.
    pub dentro: Option<String>,
    /// Con questo lì dentro la regola non vale.
    pub senza: Option<String>,
    /// Perché prima di toglierlo va guardato: Orbita da sola non può dire se conviene.
    pub dubbio: Option<String>,
    /// Il dubbio cade se accanto c'è uno di questi file.
    #[serde(default)]
    pub salvo_accanto: Vec<String>,
    /// Nomi da lasciare stare. In fondo può esserci «*».
    #[serde(default)]
    pub tranne: Vec<String>,
    /// Se c'è, fra quello che trova vale solo ciò che si chiama così. In fondo può esserci «*».
    #[serde(default)]
    pub solo: Vec<String>,
    /// Riconosce il posto ma non il contenuto: cede a ogni regola più precisa.
    #[serde(default)]
    pub generica: bool,
}

#[derive(Debug, Default)]
pub struct Lette {
    pub regole: Vec<Regola>,
    /// Le regole che non si capiscono, con il motivo. Le altre valgono lo stesso.
    pub rotte: Vec<String>,
}

/// Le regole di questo sistema. Si leggono alla prima richiesta, non all'avvio.
pub fn regole() -> &'static [Regola] {
    static QUI: OnceLock<Vec<Regola>> = OnceLock::new();
    QUI.get_or_init(|| {
        let mio = |s| s == Sistema::Tutti || cfg!(target_os = "macos") && s == Sistema::Macos || cfg!(windows) && s == Sistema::Windows;
        tutte_le_regole().regole.iter().filter(|r| mio(r.sistema)).cloned().collect()
    })
}

/// Quelle di tutti i sistemi, con gli errori.
pub fn tutte_le_regole() -> &'static Lette {
    static TUTTE: OnceLock<Lette> = OnceLock::new();
    TUTTE.get_or_init(|| leggi_regole(FILE))
}

/// Una regola alla volta: una sbagliata non ferma le altre.
pub fn leggi_regole(file: &[(&str, &str)]) -> Lette {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Pagina {
        regola: Vec<toml::Table>,
    }
    let mut lette = Lette::default();
    for (nome, testo) in file {
        let pagina: Pagina = match toml::from_str(testo) {
            Ok(p) => p,
            Err(e) => {
                lette.rotte.push(format!("{nome}: {}", e.message()));
                continue;
            }
        };
        for (i, tabella) in pagina.regola.into_iter().enumerate() {
            let quale = tabella.get("id").and_then(|v| v.as_str()).map_or_else(|| format!("numero {}", i + 1), str::to_string);
            let letta = tabella.try_into::<Regola>().map_err(|e| e.message().to_string()).and_then(|r| r.controlla().map(|()| r));
            match letta {
                Ok(r) => lette.regole.push(r),
                Err(perche) => lette.rotte.push(format!("{nome}, {quale}: {perche}")),
            }
        }
    }
    lette
}

impl Regola {
    fn controlla(&self) -> Result<(), String> {
        if !matches!(self.livello, Livello::Verde | Livello::Giallo) {
            return Err("una regola può essere solo verde o gialla".into());
        }
        if self.dove.is_empty() == self.ovunque.is_none() {
            return Err("serve «dove» oppure «ovunque»".into());
        }
        if self.ovunque.as_ref().is_some_and(|n| n.is_empty() || n.contains(['/', '\\', '*'])) {
            return Err("«ovunque» è un nome solo".into());
        }
        if !self.salvo_accanto.is_empty() && self.dubbio.is_none() {
            return Err("«salvo_accanto» vuole un «dubbio»".into());
        }
        match self.dove.iter().find(|via| posto(via).is_none()) {
            Some(via) => Err(format!("«{via}» non è un posto che una regola può indicare")),
            None => Ok(()),
        }
    }

    /// Il nome di una voce, quando quello della regola vale per tante e non basta a distinguerle.
    pub fn titolo(&self, via: &Path) -> Option<String> {
        let nome = |v: &Path| v.file_name().map(|n| n.to_string_lossy().into_owned());
        if self.ovunque.is_some() {
            return Some(format!("{}/{}", nome(via.parent()?)?, nome(via)?));
        }
        self.dove.iter().any(|d| d.ends_with("/*")).then(|| nome(via))?
    }

    /// Il nome è tra quelli da lasciare stare, o non è tra i soli ammessi?
    pub(super) fn lascia(&self, nome: &str) -> bool {
        let nome = nome.to_ascii_lowercase();
        let tra = |elenco: &[String]| elenco.iter().map(|t| t.to_ascii_lowercase()).any(|t| t.strip_suffix('*').map_or(nome == t, |inizio| nome.starts_with(inizio)));
        tra(&self.tranne) || !self.solo.is_empty() && !tra(&self.solo)
    }
}

/// «{cache}/Google/*» diventa la cartella di partenza e i nomi da seguire. `None` se è scritto male o prende tutta la cartella.
pub(super) fn posto(via: &str) -> Option<(Base, impl Iterator<Item = &str> + Clone)> {
    let (base, resto) = via.strip_prefix('{')?.split_once("}/")?;
    let base = Base::TUTTE.into_iter().find(|b| b.nome() == base)?;
    let buono = |p: &str| p == "*" || !p.is_empty() && p != "." && p != ".." && !p.contains(['*', '\\', ':']);
    resto.split('/').all(buono).then(|| (base, resto.split('/')))
}
