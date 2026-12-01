//! "Report a problem": opens the person's own mail program with a message to
//! support, already holding what is needed to diagnose it. Nothing is sent
//! until they press Send there, and they can read and edit all of it first.
//! The app sends nothing itself.

use crate::license;

const SUPPORT: &str = "support@highbough.org";

/// Mail clients and ShellExecute choke on very long links.
const MAX_DETAILS: usize = 1500;

/// What the unlock box can say about the key that was entered, without
/// repeating the key itself: how long it was, whether it had the three
/// parts, and any character a real key never holds (a stray dash, a dot
/// look-alike, a zero-width space from a web page).
pub fn key_details(entry: &str, saved: &str) -> String {
    let mut out = String::new();
    let compact: String = entry.chars().filter(|c| !c.is_whitespace()).collect();
    let parts: Vec<&str> = compact.split('.').collect();
    let lengths: Vec<String> = parts.iter().map(|p| p.chars().count().to_string()).collect();
    let mut odd: Vec<String> = Vec::new();
    for c in compact.chars() {
        if !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
            let code = format!("U+{:04X}", c as u32);
            if !odd.contains(&code) {
                odd.push(code);
            }
        }
    }
    out.push_str(&format!(
        "Key box: {} characters ({} without spaces), {} part(s) of length {}, starts with MAC1: {}\n",
        entry.chars().count(),
        compact.chars().count(),
        parts.len(),
        lengths.join("/"),
        compact.starts_with("MAC1."),
    ));
    out.push_str(&format!(
        "Unexpected characters: {}\n",
        if odd.is_empty() { "none".to_owned() } else { odd.join(" ") }
    ));
    out.push_str(&format!(
        "Key box verifies: {}\nSaved key: {} characters, verifies: {}\n",
        license::verify(entry).is_some(),
        saved.chars().count(),
        license::verify(saved).is_some(),
    ));
    out
}

/// Windows' own words for its version, e.g. "Microsoft Windows [Version 10.0.26100.1]".
fn windows_version() -> String {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("cmd")
        .args(["/C", "ver"])
        .creation_flags(0x0800_0000) // no console window
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b'\n' => out.push_str("%0D%0A"),
            b'\r' => {}
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The `mailto:` link for a report. `what` names the problem ("Licence key
/// not accepted"); `details` is whatever the app knows about it.
pub fn mailto(what: &str, version: &str, language: &str, details: &str) -> String {
    let mut details: String = details.chars().take(MAX_DETAILS).collect();
    if details.is_empty() {
        details.push_str("(none)");
    }
    let body = format!(
        "Please tell us what went wrong, and what you expected:\n\n\n\n\
         ---- Added by the app; please leave this in ----\n\
         Problem: {what}\n\
         App: MP4 to MP3 & Audio Converter {version}\n\
         Windows: {}\n\
         Language: {language}\n\
         {details}",
        windows_version()
    );
    format!(
        "mailto:{SUPPORT}?subject={}&body={}",
        encode(&format!("MP4 to MP3 & Audio Converter {version}: {what}")),
        encode(&body)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_for_a_mailto_link() {
        assert_eq!(encode("a b&c\nü"), "a%20b%26c%0D%0A%C3%BC");
    }

    #[test]
    fn the_link_goes_to_support_and_never_holds_the_key() {
        let key = "MAC1.YQ.YQ";
        let details = key_details(key, "");
        assert!(!details.contains(key));
        let link = mailto("Licence key", "0.3.1", "De", &details);
        assert!(link.starts_with("mailto:support@highbough.org?subject="));
        assert!(!link.contains(' ') && !link.contains('\n'));
    }

    #[test]
    fn spots_characters_a_real_key_never_has() {
        let d = key_details("MAC1.abc\u{2013}def.x\u{200B}y", "");
        assert!(d.contains("U+2013") && d.contains("U+200B"), "{d}");
        assert!(key_details("", "").contains("0 characters"));
    }
}
