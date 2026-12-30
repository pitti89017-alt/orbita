//! Le uniche cose che possono finire in un comando: un'azione dell'elenco, con un identificativo controllato lettera per lettera.

use orbita_platform::strumento::{Azione, Sha256, Uuid};

const U: &str = "8A60CD13-E42F-4FE3-BEA7-BBC667E7F131";
const S: &str = "sha256:883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab04855";

#[test]
fn un_identificativo_strano_non_diventa_un_azione() {
    assert_eq!(Uuid::da(U).unwrap().as_str(), U);
    assert_eq!(Sha256::da(S).unwrap().as_str(), S);
    let strani = [
        "", "all", "unavailable", "booted", "--all", "-h", "*", ".", "..", "/", "a/b", "sha256:", "\n",
        " 8A60CD13-E42F-4FE3-BEA7-BBC667E7F131", "8A60CD13-E42F-4FE3-BEA7-BBC667E7F131 ", "8A60CD13-E42F-4FE3-BEA7-BBC667E7F131\n",
        "8A60CD13-E42F-4FE3-BEA7-BBC667E7F13", "8A60CD13-E42F-4FE3-BEA7-BBC667E7F13G", "8A60CD13E42F-4FE3-BEA7-BBC667E7F1311-",
        "-A60CD13-E42F-4FE3-BEA7-BBC667E7F131", "8A60CD13-E42F-4FE3-BEA7-BBC667E7F1é1",
        "883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab04855",
        "sha256:883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab0485",
        "sha256:883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab048555",
        "sha256:883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab0485/",
        "sha256:883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab0485?",
        "sha256:883BC819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab04855",
        "sha512:883bc819d52196c8a54051e650b285a0091cc4301c67d1c4d8daba8b6ab04855",
    ];
    for s in strani {
        assert!(Uuid::da(s).is_none(), "{s:?}");
        assert!(Sha256::da(s).is_none(), "{s:?}");
    }
    let lungo = "8".repeat(100_000);
    assert!(Uuid::da(&lungo).is_none() && Sha256::da(&lungo).is_none());
}

#[test]
fn un_azione_si_scrive_e_si_rilegge_uguale() {
    let (u, s) = (Uuid::da(U).unwrap(), Sha256::da(S).unwrap());
    for a in [Azione::Simulatore(u.clone()), Azione::SistemaSimulato(u), Azione::ImmagineDocker(s), Azione::CacheDocker] {
        assert_eq!(a.to_string().parse::<Azione>().unwrap(), a);
    }
    for s in ["", "simulatore", "simulatore:", "simulatore:all", "simulatore: 8A60CD13-E42F-4FE3-BEA7-BBC667E7F131", "cache-docker:x", "immagine-docker:--force", "altro:8A60CD13-E42F-4FE3-BEA7-BBC667E7F131"] {
        assert!(s.parse::<Azione>().is_err(), "{s:?}");
    }
}
