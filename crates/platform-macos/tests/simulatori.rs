//! I simulatori di Xcode. Le risposte qui sotto hanno la forma di quelle vere di Xcode 26.6; le parti che cambiano sono scelte per la prova.

use orbita_platform::strumento::{Azione, Nota, Peso, Trovata};
use orbita_platform_macos::simulatori::capisci;

const SIMULATORI: &str = r#"{"devices" : {
  "com.apple.CoreSimulator.SimRuntime.iOS-26-5" : [
    {"dataPath" : "\/Users\/io\/Library\/Developer\/CoreSimulator\/Devices\/74815C59-F2D8-41E2-BEEC-1E9FF785356A\/data", "dataPathSize" : 18337792, "logPath" : "\/x", "udid" : "74815C59-F2D8-41E2-BEEC-1E9FF785356A", "isAvailable" : true, "deviceTypeIdentifier" : "com.apple.CoreSimulator.SimDeviceType.iPhone-17-Pro", "state" : "Shutdown", "name" : "iPhone 17 Pro", "lastBootedAt" : "2026-11-02T09:30:05Z"},
    {"udid" : "11111111-F2D8-41E2-BEEC-1E9FF785356A", "isAvailable" : true, "dataPathSize" : 900, "state" : "Booted", "name" : "iPhone Air"}
  ],
  "com.apple.CoreSimulator.SimRuntime.xrOS-26-2" : [
    {"udid" : "22222222-F2D8-41E2-BEEC-1E9FF785356A", "isAvailable" : true, "state" : "Shutdown", "name" : "Apple Vision Pro"}
  ],
  "com.apple.CoreSimulator.SimRuntime.iOS-17-0" : [
    {"udid" : "33333333-F2D8-41E2-BEEC-1E9FF785356A", "isAvailable" : false, "availabilityError" : "runtime profile not found", "dataPathSize" : 5000000000, "state" : "Shutdown", "name" : "iPhone 15"}
  ]
}}"#;

const SISTEMI: &str = r#"{
  "8A60CD13-E42F-4FE3-BEA7-BBC667E7F131" : {"build" : "23K51", "deletable" : true, "identifier" : "8A60CD13-E42F-4FE3-BEA7-BBC667E7F131", "kind" : "Patchable Cryptex Disk Image", "platformIdentifier" : "com.apple.platform.appletvsimulator", "runtimeIdentifier" : "com.apple.CoreSimulator.SimRuntime.tvOS-26-2", "sizeBytes" : 4873926514, "state" : "Ready", "version" : "26.2"},
  "9E5E88EC-EB36-46F0-B865-8CA93ABA668D" : {"deletable" : true, "identifier" : "9E5E88EC-EB36-46F0-B865-8CA93ABA668D", "runtimeIdentifier" : "com.apple.CoreSimulator.SimRuntime.iOS-26-5", "sizeBytes" : 9335565518, "state" : "Ready", "version" : "26.5"},
  "23DE9782-1A7A-4A2E-8DCA-A2A2F420BA48" : {"deletable" : false, "identifier" : "23DE9782-1A7A-4A2E-8DCA-A2A2F420BA48", "runtimeIdentifier" : "com.apple.CoreSimulator.SimRuntime.watchOS-26-2", "sizeBytes" : 1, "state" : "Ready", "version" : "26.2"},
  "44444444-1A7A-4A2E-8DCA-A2A2F420BA48" : {"deletable" : true, "identifier" : "44444444-1A7A-4A2E-8DCA-A2A2F420BA48", "runtimeIdentifier" : "com.apple.CoreSimulator.SimRuntime.xrOS-26-2", "sizeBytes" : 7, "state" : "Deleting", "version" : "26.2"}
}"#;

fn voci() -> Vec<Trovata> {
    capisci(SIMULATORI.as_bytes(), SISTEMI.as_bytes()).unwrap()
}

fn una(nome: &str) -> Trovata {
    voci().into_iter().find(|v| v.nome == nome).unwrap_or_else(|| panic!("{nome}: {:#?}", voci()))
}

#[test]
fn ogni_simulatore_dice_nome_sistema_e_peso() {
    let v = una("iPhone 17 Pro, iOS 26.5");
    assert_eq!((v.regola, v.peso, v.nota, v.quando), ("simulatore", Peso::Esatto(18_337_792), None, Some(1_793_611_805)));
    assert_eq!(v.azione.unwrap().to_string(), "simulatore:74815C59-F2D8-41E2-BEEC-1E9FF785356A");
}

#[test]
fn quelli_che_xcode_non_puo_avviare_hanno_una_regola_loro() {
    let v = una("iPhone 15, iOS 17.0");
    assert_eq!((v.regola, v.peso, v.azione.is_some()), ("simulatore-rotto", Peso::Esatto(5_000_000_000), true));
    // Per primi quelli che pesano di più.
    assert_eq!(voci().iter().find(|v| v.regola.starts_with("simulatore")).unwrap().nome, "iPhone 15, iOS 17.0");
}

#[test]
fn se_il_sistema_c_e_non_si_dice_che_manca() {
    // Xcode non lo può avviare, ma il suo sistema è qui: il motivo è un altro, e consigliare di toglierlo butterebbe via dei dati.
    let simulatori = SIMULATORI.replace(r#""udid" : "74815C59-F2D8-41E2-BEEC-1E9FF785356A", "isAvailable" : true"#, r#""udid" : "74815C59-F2D8-41E2-BEEC-1E9FF785356A", "isAvailable" : false"#);
    assert_ne!(simulatori, SIMULATORI);
    let v = capisci(simulatori.as_bytes(), SISTEMI.as_bytes()).unwrap();
    assert_eq!(v.iter().find(|v| v.nome.starts_with("iPhone 17 Pro")).unwrap().regola, "simulatore");
}

#[test]
fn due_con_lo_stesso_nome_si_distinguono() {
    let simulatori = SIMULATORI.replace("iPhone Air", "iPhone 17 Pro").replace("Booted", "Shutdown");
    let sistemi = SISTEMI.replace("SimRuntime.iOS-26-5", "SimRuntime.tvOS-26-2").replace(r#"{"deletable" : true, "identifier" : "9E5E88EC"#, r#"{"build" : "23K7", "deletable" : true, "identifier" : "9E5E88EC"#);
    let v = capisci(simulatori.as_bytes(), sistemi.as_bytes()).unwrap();
    let mut nomi: Vec<_> = v.iter().map(|v| v.nome.as_str()).filter(|n| n.contains("17 Pro") || n.contains("tvOS")).collect();
    nomi.sort_unstable();
    assert_eq!(nomi, ["iPhone 17 Pro, iOS 26.5 (11111111)", "iPhone 17 Pro, iOS 26.5 (74815C59)", "tvOS 26.2 (23K51)", "tvOS 26.2 (23K7)"]);
}

#[test]
fn se_intanto_si_accende_il_segno_cambia() {
    let segno = |s: &str| capisci(s.as_bytes(), SISTEMI.as_bytes()).unwrap().into_iter().find(|v| v.regola == "simulatore" && v.quando.is_some()).unwrap().segno;
    let prima = segno(SIMULATORI);
    assert_eq!(segno(SIMULATORI), prima);
    assert_ne!(segno(&SIMULATORI.replace("2026-11-02T09:30:05Z", "2026-12-30T15:00:00Z")), prima);
    assert_ne!(segno(&SIMULATORI.replace("iPhone 17 Pro\"", "Da tenere\"")), prima);
}

#[test]
fn acceso_non_si_propone() {
    let acceso = una("iPhone Air, iOS 26.5");
    assert_eq!((acceso.azione, acceso.nota), (None, Some(Nota::Acceso)));
    // Togliere il suo sistema lo spegnerebbe.
    let sistema = una("iOS 26.5");
    assert_eq!((sistema.azione, sistema.nota), (None, Some(Nota::Acceso)));
    assert_eq!(una("tvOS 26.2").azione, Some("sistema-simulato:8A60CD13-E42F-4FE3-BEA7-BBC667E7F131".parse::<Azione>().unwrap()));
}

#[test]
fn un_campo_che_manca_non_rompe() {
    let senza_peso = una("Apple Vision Pro, visionOS 26.2");
    assert_eq!((senza_peso.peso, senza_peso.quando, senza_peso.azione.is_some()), (Peso::NonSiSa, None, true));
    let storti = [
        r#"{"devices":{"x":[{"udid":"all","state":"Shutdown","isAvailable":true,"name":"a"},{"udid":"--all"},7,null,{}],"y":3}}"#,
        // Senza stato non si sa se è acceso: non si propone.
        r#"{"devices":{"x":[{"udid":"74815C59-F2D8-41E2-BEEC-1E9FF785356A","isAvailable":true,"name":"a"}]}}"#,
        // Senza `isAvailable` non si sa se funziona, ma si può togliere come gli altri.
        r#"{"devices":{}}"#,
    ];
    for s in storti {
        assert!(capisci(s.as_bytes(), b"{}").unwrap().iter().all(|v| v.azione.is_none()), "{s}");
    }
    for rotto in ["", "ciao", "[]", "{}", "{\"devices\":"] {
        assert!(capisci(rotto.as_bytes(), b"{}").is_none(), "{rotto}");
        assert!(capisci(SIMULATORI.as_bytes(), rotto.as_bytes()).is_none() || rotto == "{}", "{rotto}");
    }
}

#[test]
fn un_sistema_si_propone_solo_se_xcode_dice_che_si_puo() {
    assert!(voci().iter().all(|v| v.nome != "watchOS 26.2"));
    // Lo sta già togliendo qualcun altro.
    assert!(voci().iter().all(|v| v.nome != "visionOS 26.2"));
    assert_eq!(una("tvOS 26.2").peso, Peso::Almeno(4_873_926_514));
}

#[cfg(target_os = "macos")]
mod sul_mac {
    use orbita_platform::{
        comando::chiedi,
        strumento::{Adesso, Azione, Lettura, Peso, Rifiutata, Strumento, Trovata, Uuid},
    };
    use orbita_platform_macos::simulatori::Simulatori;
    use std::{path::Path, time::Duration};

    #[test]
    fn senza_xcode_la_sezione_non_c_e() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(Simulatori::con(d.path().into()).guarda(), Lettura::NonCe);
        assert_eq!(Simulatori::con("CommandLineTools".into()).guarda(), Lettura::NonCe);
    }

    /// Crea un simulatore e lo toglie: solo sulle macchine usa e getta, con `ORBITA_STRUMENTI_VERI=1`.
    #[test]
    fn con_xcode_vero() {
        if std::env::var_os("ORBITA_STRUMENTI_VERI").is_none() {
            return;
        }
        let xcrun = |a: &[&str]| {
            let u = chiedi(Path::new("/usr/bin/xcrun"), &[&["simctl"], a].concat(), Duration::from_secs(120)).unwrap();
            assert_eq!(u.codice, 0, "{a:?}: {}", String::from_utf8_lossy(&u.errori));
            String::from_utf8(u.testo).unwrap()
        };
        let s = Simulatori::del_sistema();
        let voci = || match s.guarda() {
            Lettura::Fatta(v) => v,
            altro => panic!("{altro:?}"),
        };
        let prima = voci();
        assert!(prima.iter().any(|v| v.regola == "sistema-simulato" && matches!(v.peso, Peso::Almeno(p) if p > 1 << 30)), "{prima:#?}");
        // Uguale a uno che c'è già: tipo e sistema vanno di certo d'accordo.
        let campione = prima.iter().find_map(|v| if let Some(Azione::Simulatore(u)) = &v.azione { Some(u.as_str().to_string()) } else { None }).unwrap();
        let udid = xcrun(&["clone", &campione, "Orbita di prova"]).trim().to_string();
        let mio = Azione::Simulatore(Uuid::da(&udid).unwrap());
        let dopo = voci();
        let mia: Vec<&Trovata> = dopo.iter().filter(|v| v.azione.as_ref() == Some(&mio)).collect();
        assert!(mia.len() == 1 && mia[0].nome.starts_with("Orbita di prova, "), "{mia:?}");
        assert_eq!(s.adesso(&mio), Adesso::CE(mia[0].segno.clone()));
        // Con un altro nome è sempre lui, ma non più quello che si è visto.
        xcrun(&["rename", &udid, "Da tenere"]);
        assert!(matches!(s.adesso(&mio), Adesso::CE(segno) if segno != mia[0].segno));
        assert_eq!(s.fai(&mio), Ok(()));
        assert_eq!(s.adesso(&mio), Adesso::NonCePiu);
        assert_eq!(s.fai(&mio), Err(Rifiutata::Sparita));
        // Gli altri sono rimasti tutti.
        let nomi = |v: Vec<Trovata>| {
            let mut n: Vec<_> = v.into_iter().map(|v| (v.nome, v.azione)).collect();
            n.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
            n
        };
        assert_eq!(nomi(voci()), nomi(prima));
    }
}
