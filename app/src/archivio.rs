//! Un registro che si apre la prima volta che serve. Uno alla volta: chi arriva dopo aspetta.

use crate::apri;
use orbita_core::Guasto;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub struct Archivio<D> {
    pub dove: PathBuf,
    aperto: Mutex<Option<D>>,
    apre: fn(&Path) -> Result<D, Guasto>,
    /// Mette da parte quello che non si capisce, e ne comincia uno vuoto.
    ricomincia: fn(&Path) -> Result<D, Guasto>,
}

impl<D> Archivio<D> {
    pub fn nuovo(dove: PathBuf, apre: fn(&Path) -> Result<D, Guasto>, ricomincia: fn(&Path) -> Result<D, Guasto>) -> Archivio<D> {
        Archivio { dove, aperto: Mutex::default(), apre, ricomincia }
    }

    /// Se non si apre, chi lo chiede non fa niente.
    pub fn con<T>(&self, fai: impl FnOnce(&mut D) -> Result<T, Guasto>) -> Result<T, Guasto> {
        let mut aperto = apri(&self.aperto);
        let registro = match &mut *aperto {
            Some(r) => r,
            vuoto => {
                if let Some(cartella) = self.dove.parent() {
                    fs::create_dir_all(cartella)?;
                }
                vuoto.insert((self.apre)(&self.dove)?)
            }
        };
        let fatto = fai(registro);
        if let Err(Guasto::Rovinato) = fatto {
            // Tenerlo aperto vorrebbe dire non poter fare più niente. Su Windows, finché è aperto, non si può nemmeno mettere da parte.
            *aperto = None;
            *aperto = Some((self.ricomincia)(&self.dove)?);
        }
        fatto
    }
}
