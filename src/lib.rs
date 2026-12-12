//! UnicodeKruti — Unicode <-> KrutiDev Hindi conversion helpers.
//! Full free online converter: https://unicodekruti.com/
pub const ONLINE_CONVERTER_URL: &str = "https://unicodekruti.com/";
pub fn is_unicode(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097f}').contains(&c))
}
