//! Le uniche cose che possono finire in un comando: un'azione dell'elenco, con un identificativo controllato lettera per lettera.

use orbita_platform::strumento::{Azione, Motore, Sha256, Uuid};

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
    // Quello di un Docker non ha una forma sola: conta che non possa uscire dal suo posto.
    for s in ["7TRN:IPZB:QYBB", "f5856078-bc67-4997-b15c-067e469c2ebf"] {
        assert_eq!(Motore::da(s).unwrap().as_str(), s);
    }
    for s in ["", "a b", "a@b", "a/b", "a\n", "è", &"a".repeat(101)] {
        assert!(Motore::da(s).is_none(), "{s:?}");
    }
    let lungo = "8".repeat(100_000);
    assert!(Uuid::da(&lungo).is_none() && Sha256::da(&lungo).is_none());
}

#[test]
fn un_azione_si_scrive_e_si_rilegge_uguale() {
    let (u, s, m) = (Uuid::da(U).unwrap(), Sha256::da(S).unwrap(), Motore::da("7TRN:IPZB").unwrap());
    for a in [Azione::Simulatore(u.clone()), Azione::SistemaSimulato(u), Azione::ImmagineDocker(s, m.clone()), Azione::CacheDocker(m)] {
        assert_eq!(a.to_string().parse::<Azione>().unwrap(), a);
    }
    for s in ["", "simulatore", "simulatore:", "simulatore:all", "simulatore: 8A60CD13-E42F-4FE3-BEA7-BBC667E7F131", "cache-docker", "cache-docker:x@m", "cache-docker:@", "immagine-docker:--force", "immagine-docker:--force@m", "simulatore:8A60CD13-E42F-4FE3-BEA7-BBC667E7F131@m", "altro:8A60CD13-E42F-4FE3-BEA7-BBC667E7F131"] {
        assert!(s.parse::<Azione>().is_err(), "{s:?}");
    }
    // Un'immagine senza il suo Docker non si sa a chi chiederla.
    assert!(format!("immagine-docker:{S}").parse::<Azione>().is_err());
}
