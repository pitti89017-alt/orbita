//! Cosa lascia un'app nella cartella personale. Si cerca solo per nome interno, mai per nome dell'app: indovinare
//! porterebbe via i dati di un'altra.

use crate::{Controllo, Progresso, analizza, pulizia::{Salto, guarda}};
use orbita_platform::{Aperta, Lettore, Tipo};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

/// Di che cosa si tratta, per spiegarlo a chi guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cosa {
    App,
    Cache,
    Registri,
    /// Com'erano le finestre l'ultima volta.
    Finestre,
    Dati,
    Impostazioni,
    Contenitore,
    /// Cookie e dati dei siti che l'app ha aperto dentro di sé.
    Web,
    /// Una voce che fa partire un pezzo dell'app all'accesso.
    Avvio,
}

impl Cosa {
    /// Si propone già spuntata: si rifà da sola, o senza l'app non serve a nessuno. Dove possono esserci account o
    /// lavori no.
    pub fn proposto(self) -> bool {
        matches!(self, Cosa::App | Cosa::Cache | Cosa::Registri | Cosa::Finestre)
    }

    /// Un nome breve, da cui la finestra ricava le frasi.
    pub fn chiave(self) -> &'static str {
        match self {
            Cosa::App => "app",
            Cosa::Cache => "cache",
            Cosa::Registri => "registri",
            Cosa::Finestre => "finestre",
            Cosa::Dati => "dati",
            Cosa::Impostazioni => "impostazioni",
            Cosa::Contenitore => "contenitore",
            Cosa::Web => "web",
            Cosa::Avvio => "avvio",
        }
    }
}

/// Di un nome interno così si possono cercare i file? Almeno tre pezzi, di lettere, cifre, «-» e «_»; non di Apple e non di Orbita.
pub fn id_valido(id: &str) -> bool {
    let basso = id.to_ascii_lowercase();
    let pezzo = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    id.len() <= 200 && id.split('.').count() >= 3 && id.split('.').all(pezzo) && !basso.starts_with("com.apple.") && !basso.starts_with("com.orbita.")
}

/// Dove un'app con questo nome interno tiene le sue cose.
fn posti(personale: &Path, id: &str) -> [(PathBuf, Cosa); 8] {
    let in_libreria = |dove: &str, nome: String| personale.join("Library").join(dove).join(nome);
    [
        (in_libreria("Application Support", id.into()), Cosa::Dati),
        (in_libreria("Caches", id.into()), Cosa::Cache),
        (in_libreria("Preferences", format!("{id}.plist")), Cosa::Impostazioni),
        (in_libreria("Containers", id.into()), Cosa::Contenitore),
        (in_libreria("Saved Application State", format!("{id}.savedState")), Cosa::Finestre),
        (in_libreria("HTTPStorages", id.into()), Cosa::Web),
        (in_libreria("WebKit", id.into()), Cosa::Web),
        (in_libreria("Logs", id.into()), Cosa::Registri),
    ]
}

/// L'app che si sta disinstallando, e quello che per lei si apre. Si costruisce solo con [`DaTogliere::nuova`].
#[derive(Debug, Clone)]
pub struct DaTogliere {
    app: PathBuf,
    id: String,
    /// È un'app del Mac, che si toglie tutta insieme senza guardare cosa c'è dentro.
    pacchetto: bool,
    residui: Vec<(PathBuf, Cosa)>,
    /// L’app l’ha già tolta il suo programma di rimozione: resta quello che ha lasciato.
    tolta: bool,
}

impl DaTogliere {
    /// `None` se `app` non è un'app di una di quelle cartelle, o di una loro sottocartella.
    ///
    /// `altre`: dove sono le app con lo stesso nome interno; se ce n'è un'altra, i file si tengono: servono a lei.
    /// `agenti`: le voci di avvio, ciascuna con il programma che fa partire.
    pub fn nuova(personale: &Path, app: &Path, id: &str, cartelle: &[PathBuf], altre: &[PathBuf], agenti: &[(PathBuf, PathBuf)]) -> Option<DaTogliere> {
        let e_app = |v: &Path| v.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"));
        let su = app.parent()?;
        let in_una_cartella = cartelle.iter().any(|c| c == su || su.parent() == Some(c) && !e_app(su));
        if !app.is_absolute() || !e_app(app) || !in_una_cartella {
            return None;
        }
        let uguale = |a: &Path, b: &Path| a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase();
        let mut residui = Vec::new();
        if id_valido(id) && altre.iter().all(|a| uguale(a, app)) {
            let le_sue_voci = personale.join("Library/LaunchAgents");
            let avvio = agenti.iter().filter(|(voce, programma)| voce.parent() == Some(&le_sue_voci) && programma.starts_with(app));
            let possibili = posti(personale, id).into_iter().chain(avvio.map(|(voce, _)| (voce.clone(), Cosa::Avvio)));
            let mut visti = BTreeSet::new();
            residui.extend(possibili.filter(|(via, _)| via.symlink_metadata().is_ok_and(|m| !m.is_symlink()) && visti.insert(via.clone())));
        }
        Some(DaTogliere { app: app.into(), id: id.into(), pacchetto: true, residui, tolta: false })
    }

    /// Windows: la cartella che un programma disinstallato ha lasciato in `programmi`, cioè «AppData\Local\Programs».
    /// `None` se non è proprio una delle sue cartelle. Chi la chiama ha già visto che il programma non c'è più.
    pub fn rimasta(programmi: &Path, cartella: &Path) -> Option<DaTogliere> {
        // «Common» è dei pezzi che più programmi usano insieme.
        let di_tutti = cartella.file_name().is_some_and(|n| n.eq_ignore_ascii_case("common"));
        let sua = !di_tutti && cartella.is_absolute() && cartella.parent() == Some(programmi) && cartella.symlink_metadata().is_ok_and(|m| m.is_dir());
        sua.then(|| DaTogliere { app: cartella.into(), id: String::new(), pacchetto: false, residui: Vec::new(), tolta: false })
    }

    /// Dopo il programma di rimozione del Mac: quello che l’app ha lasciato si toglie senza di lei.
    /// `None` se l’app c’è ancora, o se ce n’è un’altra copia, a cui quei file servono.
    pub fn senza_app(&self, altre: &[PathBuf]) -> Option<DaTogliere> {
        let sparita = self.app.symlink_metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        (self.pacchetto && sparita && altre.is_empty()).then(|| DaTogliere { tolta: true, ..self.clone() })
    }

    pub(crate) fn tolta(&self) -> bool {
        self.tolta
    }

    pub fn app(&self) -> &Path {
        &self.app
    }

    /// L'app del Mac che si sposta intera, senza guardare i nomi di quello che contiene.
    pub(crate) fn intera(&self) -> Option<&Path> {
        self.pacchetto.then_some(&*self.app)
    }

    /// Quello che ha lasciato in giro, senza l'app.
    pub fn residui(&self) -> &[(PathBuf, Cosa)] {
        &self.residui
    }

    /// Il nome che si legge sotto la sua icona.
    pub fn nome(&self) -> String {
        let nome = if self.pacchetto { self.app.file_stem() } else { self.app.file_name() };
        nome.unwrap_or_default().to_string_lossy().into_owned()
    }

    /// Né lei né un suo pezzo devono essere in funzione.
    pub(crate) fn chiusa(&self, aperte: Option<&[Aperta]>) -> Result<(), Salto> {
        let (id, nome) = (self.id.to_lowercase(), self.nome());
        let sua = |a: &Aperta| {
            let chi = a.chi.to_lowercase();
            // Senza il suo nome interno resta quello che si legge.
            if id.is_empty() { a.nome.to_lowercase() == nome.to_lowercase() } else { chi.strip_prefix(&id).is_some_and(|r| r.is_empty() || r.starts_with('.')) }
        };
        if aperte.ok_or(Salto::InUso)?.iter().any(sua) { Err(Salto::AppAperta(nome)) } else { Ok(()) }
    }
}

/// Quanto pesa un'app con quello che ha lasciato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peso {
    /// Spazio occupato sul disco.
    pub byte: u64,
    /// Qualcosa non si è potuto leggere: pesa almeno così.
    pub parziale: bool,
}

/// Misura l'app e i suoi residui, ognuno una volta sola. `None` se si è annullato a metà.
pub fn pesa(d: &DaTogliere, lettore: &dyn Lettore, controllo: &Controllo) -> Option<Peso> {
    let mut peso = Peso { byte: 0, parziale: false };
    for via in std::iter::once(d.app()).chain(d.residui().iter().map(|(v, _)| v.as_path())) {
        let uno = pesa_via(via, lettore, controllo)?;
        peso.byte += uno.byte;
        peso.parziale |= uno.parziale;
    }
    Some(peso)
}

/// Quanto pesa un file o una cartella. Un collegamento non si segue, e non pesa.
pub fn pesa_via(via: &Path, lettore: &dyn Lettore, controllo: &Controllo) -> Option<Peso> {
    if !controllo.si_continua() {
        return None;
    }
    let (byte, parziale) = match guarda(via) {
        Ok(Some(g)) if g.voce.tipo == Tipo::Cartella => match analizza(via, lettore, 2, controllo, &Progresso::default()) {
            Ok(e) => (e.totale.occupata, e.illeggibili > 0),
            Err(_) => (0, true),
        },
        Ok(Some(g)) if g.voce.tipo == Tipo::File => (g.voce.occupata, false),
        // Un collegamento, o qualcos'altro: non è roba sua da contare.
        Ok(_) => (0, false),
        Err(_) => (0, true),
    };
    controllo.si_continua().then_some(Peso { byte, parziale })
}
