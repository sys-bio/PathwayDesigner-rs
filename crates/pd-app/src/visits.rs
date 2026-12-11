//! The visitor counter at the right of the menu bar (SPEC-Rust §14.6).
//!
//! GoatCounter (hsauro-pathwaydesigner.goatcounter.com) counts visits to the
//! published web app: index.html loads its script there only. Here the app
//! reads that page's count and shows it as "1,234 visits", a link to the
//! dashboard. Nothing is shown on the desktop, in local builds, in copies
//! hosted elsewhere, or when the count can't be read (GoatCounter blocked, or
//! the site's "allow using the visitor counter" setting off).

use eframe::egui;

use crate::gallery::{Pending, fetch, take};

pub const DASHBOARD: &str = "https://hsauro-pathwaydesigner.goatcounter.com";

/// The page's visit count, once read.
#[derive(Default)]
pub struct Visits {
    pending: Option<Pending>,
    count: Option<String>,
}

impl Visits {
    /// Starts reading the count, on the published web app only.
    pub fn start(ctx: &egui::Context) -> Self {
        let mut visits = Self::default();
        if let Some(path) = published_path() {
            let url = format!("{DASHBOARD}/counter/{}.json", encode(&path));
            visits.pending = Some(fetch(ctx, url));
        }
        visits
    }

    /// "1,234 visits", once known.
    pub fn label(&mut self) -> Option<String> {
        if let Some(result) = self.pending.as_ref().and_then(take) {
            self.pending = None;
            self.count = result.ok().and_then(|text| parse(&text));
        }
        self.count.as_ref().map(|n| {
            if n == "1" {
                "1 visit".to_owned()
            } else {
                format!("{n} visits")
            }
        })
    }
}

/// The count in GoatCounter's reply, `{"count": "1,234"}` (a string, or in
/// older versions a number).
fn parse(text: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(text).ok()?;
    match &json["count"] {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// The page's path, when it is the published app; the same test as
/// index.html's.
#[cfg(target_arch = "wasm32")]
fn published_path() -> Option<String> {
    let location = web_sys::window()?.location();
    let host = location.hostname().ok()?;
    let path = location.pathname().ok()?;
    (host == "sys-bio.github.io" && path.starts_with("/PathwayDesigner-rs/")).then_some(path)
}

#[cfg(not(target_arch = "wasm32"))]
fn published_path() -> Option<String> {
    None
}

/// `path` percent-encoded as one URL component, as GoatCounter wants it.
fn encode(path: &str) -> String {
    let mut out = String::new();
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_count() {
        assert_eq!(parse(r#"{"count": "1,234"}"#).as_deref(), Some("1,234"));
        assert_eq!(parse(r#"{"count": 7}"#).as_deref(), Some("7"));
        assert_eq!(parse(r#"{"count": ""}"#), None);
        assert_eq!(parse("<html>Error 403</html>"), None);
    }

    #[test]
    fn encodes_the_path() {
        assert_eq!(encode("/PathwayDesigner-rs/"), "%2FPathwayDesigner-rs%2F");
        assert_eq!(encode("/a b/index.html"), "%2Fa%20b%2Findex.html");
    }

    #[test]
    fn one_visit_is_singular() {
        let mut v = Visits {
            pending: None,
            count: Some("1".into()),
        };
        assert_eq!(v.label().as_deref(), Some("1 visit"));
        v.count = Some("2,000".into());
        assert_eq!(v.label().as_deref(), Some("2,000 visits"));
    }
}
