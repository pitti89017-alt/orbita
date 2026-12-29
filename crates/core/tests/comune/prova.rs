//! Il computer di prova, più un Cestino e un registro: serve a chi sposta davvero.

use super::{Banco, CestinoDiProva, MB, Scena, ora};
use orbita_core::{
    Controllo,
    pulizia::{Adesso, Piano, Registro, Riepilogo, Sistema, Stato, VoceRegistro, esegui, percorso_vero},
};
use std::{fs, path::Path, sync::Arc};

/// Un computer di prova con il suo Cestino e il suo registro.
pub struct Prova {
    pub s: Scena,
    pub cestino: CestinoDiProva,
    pub registro: Registro,
    pub controllo: Arc<Controllo>,
}

impl Prova {
    pub fn nuova(b: Banco) -> Prova {
        Prova::con_scena(Scena::nuova(b))
    }

    pub fn con_scena(s: Scena) -> Prova {
        let b = &s.b;
        // Fuori dall'analisi, come nella realtà il Cestino è fuori da quello che si può scegliere.
        let accanto = b.radice.join("..").canonicalize().unwrap().join(format!("{}-fuori", b.radice.file_name().unwrap().to_str().unwrap()));
        fs::create_dir_all(&accanto).unwrap();
        let accanto = percorso_vero(&accanto).unwrap();
        Prova { s, cestino: CestinoDiProva::nuovo(accanto.join("Cestino")), registro: Registro::apri(&accanto.join("registro.db")).unwrap(), controllo: Arc::default() }
    }

    pub fn fuori(&self) -> &Path {
        self.cestino.dove.parent().unwrap()
    }

    pub fn esegui(&mut self, piano: Piano) -> Riepilogo {
        self.con(piano, &|| ora(&[]))
    }

    pub fn con(&mut self, piano: Piano, adesso: &dyn Fn() -> Adesso<'static>) -> Riepilogo {
        esegui(piano, &self.cestino, &mut self.registro, &self.s.protetti, adesso, &self.controllo, &|_| ())
    }

    pub fn nel_registro(&self) -> Vec<VoceRegistro> {
        self.registro.operazioni().unwrap().into_iter().flat_map(|o| o.voci).collect()
    }

    pub fn stati(&self) -> Vec<Stato> {
        self.nel_registro().iter().map(|v| v.stato).collect()
    }
}

impl Drop for Prova {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.fuori());
    }
}

pub fn cache(nomi: &[&str]) -> Banco {
    let b = Banco::nuovo(Sistema::Macos);
    for n in nomi {
        b.file(&format!("{{cache}}/{n}/dentro/x"), MB);
    }
    b
}
