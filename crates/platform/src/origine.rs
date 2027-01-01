//! Da dove viene un file scaricato: solo il sito. L'indirizzo intero può contenere codici privati, e non esce da qui.

/// Il sito di un indirizzo web e nient'altro: niente utente, porta, percorso o parametri.
pub fn sito_di(indirizzo: &str) -> Option<String> {
    let indirizzo = indirizzo.trim();
    let (schema, resto) = indirizzo.strip_prefix("blob:").unwrap_or(indirizzo).split_once("://")?;
    if !["http", "https", "ftp"].iter().any(|s| s.eq_ignore_ascii_case(schema)) {
        return None;
    }
    // Il nome del server finisce al primo «/», «?», «#» o «\\»; davanti possono esserci utente e password.
    let chi = resto.split(['/', '?', '#', '\\']).next()?;
    let chi = chi.rsplit_once('@').map_or(chi, |(_, dopo)| dopo);
    let sito = chi.split_once(':').map_or(chi, |(prima, _)| prima).trim_end_matches('.').to_ascii_lowercase();
    let sito = sito.strip_prefix("www.").unwrap_or(&sito);
    let pezzo = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    (sito.len() <= 253 && sito.contains('.') && sito.split('.').all(pezzo)).then(|| sito.to_string())
}

/// Windows: il testo del flusso «Zone.Identifier».
pub fn sito_di_zona(testo: &str) -> Option<String> {
    let valore = |nome: &str| testo.lines().find_map(|r| r.trim().strip_prefix(nome)).and_then(sito_di);
    valore("HostUrl=").or_else(|| valore("ReferrerUrl="))
}

/// Mac: l'elenco «da dove». Prima l'indirizzo del file, poi la pagina. Per la posta ci sono mittente, oggetto e
/// messaggio: l'oggetto lo sceglie chi manda, e un sito preso da lì direbbe il falso. Non si mostra niente.
pub fn sito_di_elenco(indirizzi: &[String]) -> Option<String> {
    // Un browser mette per primo un indirizzo, o niente: un nome o un oggetto no.
    let indirizzo = |i: &str| i.is_empty() || (!i.contains(char::is_whitespace) && i.split_once(':').is_some_and(|(s, _)| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))));
    if !indirizzi.first().is_some_and(|i| indirizzo(i.trim())) || indirizzi.iter().any(|i| i.trim_start().starts_with("message:")) {
        return None;
    }
    indirizzi.iter().take(2).find_map(|i| sito_di(i))
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn di_un_indirizzo_si_mostra_solo_il_sito() {
        for (indirizzo, sito) in [
            ("https://github.com/pitti/orbita/releases/download/v1/app.dmg", "github.com"),
            ("https://utente:segreto@files.example.org:8443/a?token=abc#x", "files.example.org"),
            ("http://WWW.Esempio.IT./x", "esempio.it"),
            ("blob:https://web.whatsapp.com/1234-abcd", "web.whatsapp.com"),
            // La barra al contrario vale come quella giusta: il sito è il primo.
            ("https://cattivo.example\\@buono.example/", "cattivo.example"),
            (" https://example.com ", "example.com"),
        ] {
            assert_eq!(sito_di(indirizzo).as_deref(), Some(sito), "{indirizzo}");
        }
        // Il file viene da dove è stato preso; la pagina serve solo se quell'indirizzo non dice niente.
        let zona = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://github.com/x\r\nHostUrl=https://objects.githubusercontent.com/y?sig=z\r\n";
        assert_eq!(sito_di_zona(zona).as_deref(), Some("objects.githubusercontent.com"));
        assert_eq!(sito_di_zona("HostUrl=about:internet\nReferrerUrl=https://example.com/p").as_deref(), Some("example.com"));
        let elenco = |v: &[&str]| sito_di_elenco(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(elenco(&["https://dl.example.com/x", "https://example.com/pagina"]).as_deref(), Some("dl.example.com"));
        assert_eq!(elenco(&["about:blank", "https://example.com/p"]).as_deref(), Some("example.com"));
    }

    #[test]
    fn un_origine_che_non_si_capisce_non_si_mostra() {
        for indirizzo in ["", "about:internet", "data:text/plain;base64,aGk=", "file:///Users/x/y", "message:%3Cabc@x%3E", "Mario Rossi <mario@x.it>", "https://[::1]/x", "https:///x", "https://пример.рф/", "https://solo-nome/x", "https://a..b/x"] {
            assert_eq!(sito_di(indirizzo), None, "{indirizzo}");
        }
        assert_eq!(sito_di_zona("[ZoneTransfer]\r\nZoneId=3\r\n"), None);
        assert_eq!(sito_di_elenco(&[]), None);
        // Un allegato di posta porta mittente e oggetto: non si mostrano, nemmeno se l'oggetto è un indirizzo.
        let posta = ["Mario <m@x.it>", "Foto", "https://example.com/non-contare"].map(String::from);
        assert_eq!(sito_di_elenco(&posta), None);
        for posta in [["Mario <m@x.it>", "https://banca.example/", "message:%3Cabc%3E"], ["m@x.it", "https://banca.example/", ""], ["", "https://banca.example/", "message:%3Cabc%3E"]] {
            assert_eq!(sito_di_elenco(&posta.map(String::from)), None, "{posta:?}");
        }
        // Un browser può lasciare vuoto l'indirizzo del file: resta la pagina.
        assert_eq!(sito_di_elenco(&["", "https://example.com/p"].map(String::from)).as_deref(), Some("example.com"));
    }
}
