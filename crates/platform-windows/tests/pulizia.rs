#![cfg(windows)]
//! Quello che serve prima di proporre di togliere qualcosa.

use orbita_platform::{Lettore, Voce};
use orbita_platform_windows::{LettoreBlocco, LettorePreciso, aperte, guarda, sincronizzato};
use std::{collections::BTreeMap, ffi::OsString, fs, os::windows::ffi::OsStrExt, path::Path, process::Command, ptr::null};
use windows_sys::{
    Win32::Storage::CloudFilters::{
        CF_HYDRATION_POLICY, CF_HYDRATION_POLICY_FULL, CF_POPULATION_POLICY, CF_POPULATION_POLICY_ALWAYS_FULL, CF_REGISTER_FLAG_NONE, CF_SYNC_POLICIES, CF_SYNC_REGISTRATION,
        CfRegisterSyncRoot, CfUnregisterSyncRoot,
    },
    core::GUID,
};

fn voci(l: &dyn Lettore, d: &Path) -> BTreeMap<OsString, Voce> {
    let mut m = BTreeMap::new();
    l.leggi(d, &mut |v| {
        m.insert(v.nome.clone(), v);
    })
    .unwrap();
    m
}

#[test]
fn si_sa_quanti_nomi_ha_un_file() {
    let d = tempfile::tempdir().unwrap();
    let radice = orbita_core::pulizia::percorso_vero(d.path()).unwrap();
    fs::write(radice.join("uno"), vec![7; 1 << 20]).unwrap();
    fs::write(radice.join("due"), vec![7; 1 << 20]).unwrap();
    fs::hard_link(radice.join("due"), radice.join("altro nome")).unwrap();
    fs::create_dir(radice.join("cartella")).unwrap();
    let v = voci(&LettorePreciso, &radice);
    let nomi = |n: &str| v[&OsString::from(n)].nomi;
    assert_eq!((nomi("uno"), nomi("due"), nomi("altro nome")), (1, 2, 2));
    assert_eq!(v[&OsString::from("due")].id, v[&OsString::from("altro nome")].id);
    // Guardando il file da solo la risposta è la stessa.
    let sola = guarda(&radice.join("due")).unwrap().unwrap().voce;
    assert_eq!((sola.nomi, sola.occupata, sola.logica), (2, v[&OsString::from("due")].occupata, 1 << 20));
    assert!(voci(&LettoreBlocco, &radice).values().all(|v| v.nomi == 0));
}

#[test]
fn un_file_solo_nel_cloud_si_riconosce() {
    let d = tempfile::tempdir().unwrap();
    let radice = orbita_core::pulizia::percorso_vero(d.path()).unwrap();
    fs::write(radice.join("lontano"), "x").unwrap();
    // Lo stesso segno che mettono i programmi di sincronizzazione.
    assert!(Command::new("attrib").arg("+O").arg(radice.join("lontano")).status().unwrap().success());
    assert!(guarda(&radice.join("lontano")).unwrap().unwrap().voce.solo_cloud);
    assert!(voci(&LettorePreciso, &radice)[&OsString::from("lontano")].solo_cloud);
}

#[test]
fn si_vedono_i_programmi_aperti() {
    let io = std::env::current_exe().unwrap().file_name().unwrap().to_str().unwrap().to_string();
    let aperte = aperte().unwrap();
    assert!(aperte.iter().any(|a| a.chi == io), "{io}: {aperte:?}");
    let servizio = aperte.iter().find(|a| a.chi.eq_ignore_ascii_case("svchost.exe")).unwrap();
    assert_eq!(servizio.nome, "Svchost");
}

fn testo(t: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    t.as_ref().encode_wide().chain([0]).collect()
}

/// Una cartella sincronizzata vera, fatta con la stessa funzione che usano OneDrive e gli altri.
#[test]
fn una_cartella_sincronizzata_si_riconosce() {
    let d = tempfile::tempdir().unwrap();
    let radice = orbita_core::pulizia::percorso_vero(d.path()).unwrap();
    for c in ["nuvola/dentro", "normale"] {
        fs::create_dir_all(radice.join(c)).unwrap();
    }
    // Se su questo disco nessuno ha mai sincronizzato niente, Windows risponde in un altro modo.
    let chiedi = |vie: &[&str]| vie.iter().map(|p| sincronizzato(&radice.join(p)).map_err(|e| e.to_string())).collect::<Vec<_>>();
    assert_eq!(chiedi(&["nuvola/dentro", "normale"]), [Ok(false), Ok(false)]);
    let nuvola = testo(radice.join("nuvola"));
    let (nome, versione) = (testo("Prova di Orbita"), testo("1"));
    let chi = CF_SYNC_REGISTRATION {
        StructSize: size_of::<CF_SYNC_REGISTRATION>() as u32,
        ProviderName: nome.as_ptr(),
        ProviderVersion: versione.as_ptr(),
        SyncRootIdentity: null(),
        FileIdentity: null(),
        ProviderId: GUID::from_u128(0x6f72_6269_7461_4000_8000_7072_6f76_6121),
        ..Default::default()
    };
    let come = CF_SYNC_POLICIES {
        StructSize: size_of::<CF_SYNC_POLICIES>() as u32,
        Hydration: CF_HYDRATION_POLICY { Primary: CF_HYDRATION_POLICY_FULL, Modifier: 0 },
        Population: CF_POPULATION_POLICY { Primary: CF_POPULATION_POLICY_ALWAYS_FULL, Modifier: 0 },
        ..Default::default()
    };
    let registra = || {
        // SAFETY: percorsi e nomi finiscono con zero, le strutture dicono quanto sono grandi e restano vive per tutta la chiamata.
        let esito = unsafe { CfRegisterSyncRoot(nuvola.as_ptr(), &chi, &come, CF_REGISTER_FLAG_NONE) };
        assert_eq!(esito, 0, "{esito:x}");
    };
    const VIE: [&str; 4] = ["nuvola", "nuvola/dentro", "nuvola/dentro/file.txt", "normale"];
    let attesi = [Ok(true), Ok(true), Ok(true), Ok(false)];
    registra();
    fs::write(radice.join("nuvola/dentro/file.txt"), "x").unwrap();
    assert_eq!(chiedi(&VIE), attesi);
    // Leggendo la cartella che la contiene si vede senza chiederlo: serve a chi sceglie una cartella grande a mano.
    let segnate = |v: BTreeMap<OsString, Voce>| v.into_iter().filter(|(_, v)| v.sincronizzata).map(|(n, _)| n).collect::<Vec<_>>();
    for l in [&LettorePreciso as &dyn Lettore, &LettoreBlocco] {
        assert_eq!(segnate(voci(l, &radice)), ["nuvola"], "{}", l.nome());
    }
    assert!(guarda(&radice.join("nuvola")).unwrap().unwrap().voce.sincronizzata);
    // SAFETY: il percorso finisce con zero.
    assert_eq!(unsafe { CfUnregisterSyncRoot(nuvola.as_ptr()) }, 0);
    assert_eq!(chiedi(&["nuvola"]), [Ok(false)]);
    assert!(sincronizzato(&radice.join("non c'è")).is_err());

    // Sulla macchina di prova, e solo lì, si spegne la sincronizzazione di Windows: la cartella va riconosciuta lo stesso.
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        let filtro = |cosa: &str| Command::new("fltmc").args([cosa, "cldflt"]).arg(radice.components().next().unwrap().as_os_str()).output().unwrap();
        registra();
        let staccato = filtro("detach");
        let spenta = chiedi(&VIE);
        println!("filtro riattaccato: {:?}", filtro("attach"));
        assert!(staccato.status.success(), "{staccato:?}");
        assert_eq!(spenta, attesi, "con la sincronizzazione spenta");
    }
}
