//! Détection des liens de visioconférence.
//!
//! Priorité à la visio déclarée par le fournisseur (`conferenceData` chez
//! Google), puis recherche d'un lien connu dans le lieu, puis dans la
//! description (qui peut contenir du HTML).

use serde::{Deserialize, Serialize};
use url::Url;

use crate::model::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConferenceKind {
    GoogleMeet,
    Zoom,
    Teams,
    Jitsi,
    Webex,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conference {
    pub kind: ConferenceKind,
    pub join_url: Url,
}

impl Conference {
    /// Construit une visio à partir d'une URL, uniquement si elle est en
    /// HTTPS (on ne lance jamais autre chose dans le navigateur).
    pub fn from_url(raw: &str) -> Option<Self> {
        let url = Url::parse(raw).ok()?;
        if url.scheme() != "https" || url.host_str().is_none() {
            return None;
        }
        let kind = classify(&url).unwrap_or(ConferenceKind::Other);
        Some(Self {
            kind,
            join_url: url,
        })
    }
}

/// Type de visio reconnu d'après l'hôte, `None` si inconnu.
pub fn classify(url: &Url) -> Option<ConferenceKind> {
    let host = url.host_str()?.to_ascii_lowercase();
    let is = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    let path = url.path();
    if host == "meet.google.com" && path.len() > 1 {
        Some(ConferenceKind::GoogleMeet)
    } else if is("zoom.us")
        && ["/j/", "/my/", "/w/", "/s/"]
            .iter()
            .any(|p| path.starts_with(p))
    {
        Some(ConferenceKind::Zoom)
    } else if (host == "teams.microsoft.com" || host == "teams.live.com") && path.len() > 1 {
        Some(ConferenceKind::Teams)
    } else if host == "meet.jit.si" && path.len() > 1 {
        Some(ConferenceKind::Jitsi)
    } else if is("webex.com") && path.len() > 1 {
        Some(ConferenceKind::Webex)
    } else {
        None
    }
}

/// Premier lien de visio *reconnu* dans un texte libre ou HTML.
pub fn find_in_text(text: &str) -> Option<Conference> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')'))
        .filter_map(|token| {
            let start = token.find("https://")?;
            let candidate = token[start..].trim_end_matches(['.', ',', ';', ':', '!', '?']);
            Some(candidate.replace("&amp;", "&"))
        })
        .filter_map(|candidate| Url::parse(&candidate).ok())
        .find_map(|url| {
            classify(&url).map(|kind| Conference {
                kind,
                join_url: url,
            })
        })
}

/// Visio à proposer pour un événement (bouton « Rejoindre »).
pub fn detect(event: &Event) -> Option<Conference> {
    event
        .conference
        .clone()
        .or_else(|| event.location.as_deref().and_then(find_in_text))
        .or_else(|| event.description.as_deref().and_then(find_in_text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_common_providers() {
        let cases = [
            (
                "https://meet.google.com/abc-defg-hij",
                ConferenceKind::GoogleMeet,
            ),
            (
                "https://us02web.zoom.us/j/123456789?pwd=x",
                ConferenceKind::Zoom,
            ),
            (
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting",
                ConferenceKind::Teams,
            ),
            ("https://meet.jit.si/MaReunion", ConferenceKind::Jitsi),
            ("https://acme.webex.com/meet/jdoe", ConferenceKind::Webex),
        ];
        for (raw, kind) in cases {
            let url = Url::parse(raw).unwrap();
            assert_eq!(classify(&url), Some(kind), "{raw}");
        }
    }

    #[test]
    fn rejects_lookalike_hosts() {
        let url = Url::parse("https://zoom.us.evil.example/j/1").unwrap();
        assert_eq!(classify(&url), None);
        let url = Url::parse("https://notzoom.us/j/1").unwrap();
        assert_eq!(classify(&url), None);
    }

    #[test]
    fn finds_link_in_html_description() {
        let html = r#"Rejoindre : <a href="https://meet.google.com/abc-defg-hij?authuser=0&amp;hs=1">ici</a>."#;
        let conf = find_in_text(html).unwrap();
        assert_eq!(conf.kind, ConferenceKind::GoogleMeet);
        assert_eq!(
            conf.join_url.as_str(),
            "https://meet.google.com/abc-defg-hij?authuser=0&hs=1"
        );
    }

    #[test]
    fn ignores_plain_http_and_unknown_links() {
        assert!(find_in_text("http://meet.google.com/abc-defg-hij").is_none());
        assert!(find_in_text("Voir https://example.com/agenda.").is_none());
    }

    #[test]
    fn from_url_requires_https() {
        assert!(Conference::from_url("javascript:alert(1)").is_none());
        assert!(Conference::from_url("http://meet.google.com/x").is_none());
        let other = Conference::from_url("https://visio.example.org/salle").unwrap();
        assert_eq!(other.kind, ConferenceKind::Other);
    }
}
