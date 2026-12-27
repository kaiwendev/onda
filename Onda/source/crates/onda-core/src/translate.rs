//! Lyrics in the language of the listener, by the free service MyMemory. It takes 500 bytes at once
//! and some thousand letters a day, so every line is asked for once and what came is kept.
use crate::client::ApiClient;
use serde_json::Value;
use std::collections::HashMap;

const MOST: usize = 480;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The free letters of this day are used up.
    Spent,
    Failed,
}
#[derive(Debug, PartialEq)]
enum Answer {
    Lines(Vec<String>),
    /// It is in that language already.
    Same,
}

/// The language a line is in, as far as its letters tell. Many songs change it from line to line.
/// `kana` is whether the song has Japanese letters: its Chinese ones are Japanese then, too.
fn letters(line: &str, kana: bool) -> Option<&'static str> {
    let mut han = false;
    for c in line.chars() {
        match c as u32 {
            0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af => return Some("ko"),
            0x3040..=0x30ff => return Some("ja"),
            0x3400..=0x9fff => han = true,
            0x0370..=0x03ff => return Some("el"),
            0x0400..=0x04ff => return Some("ru"),
            0x0590..=0x05ff => return Some("he"),
            0x0600..=0x06ff => return Some("ar"),
            0x0900..=0x097f => return Some("hi"),
            0x0e00..=0x0e7f => return Some("th"),
            _ => (),
        }
    }
    han.then_some(if kana { "ja" } else { "zh-CN" })
}
/// The language as the service calls it, without the country.
fn short(language: &str) -> &str {
    language.split(['-', '_']).next().unwrap_or(language)
}
/// The different lines that have words, by language and put together as far as they fit into one
/// request. `song` is the language of all of it, when it is known. Lines in the language `to` stay out.
fn parcels<'a>(lines: &'a [String], song: Option<&'a str>, to: &str) -> Vec<(&'a str, Vec<&'a str>)> {
    let kana = lines.iter().any(|l| letters(l, false) == Some("ja"));
    let song = song.filter(|s| short(s).len() == 2);
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<(&str, Vec<&str>, usize)> = Vec::new();
    for l in lines.iter().map(|l| l.trim()).filter(|l| l.chars().any(char::is_alphabetic) && l.len() <= MOST) {
        if !seen.insert(l) {
            continue;
        }
        let from = match letters(l, kana) {
            // Languages share letters: the song may be Ukrainian or Persian.
            Some(by) => song.filter(|s| matches!((by, short(s)), ("ru", "uk" | "be" | "bg" | "sr" | "mk" | "kk") | ("ar", "fa" | "ur") | ("hi", "mr" | "ne") | ("zh-CN", "zh"))).unwrap_or(by),
            // Latin letters in a Korean song are most likely English, but the service finds out.
            None => song.filter(|s| !matches!(short(s), "ko" | "ja" | "zh" | "el" | "ru" | "uk" | "be" | "bg" | "he" | "ar" | "fa" | "ur" | "hi" | "mr" | "ne" | "th")).unwrap_or("autodetect"),
        };
        if short(from) == to {
            continue;
        }
        match out.iter_mut().rev().find(|p| p.0 == from).filter(|p| p.2 + l.len() < MOST) {
            Some(p) => {
                p.1.push(l);
                p.2 += l.len() + 1
            }
            None => out.push((from, vec![l], l.len() + 1)),
        }
    }
    // What is surely foreign goes first, in case the letters of the day run out.
    out.sort_by_key(|p| p.0 == "autodetect");
    out.into_iter().map(|p| (p.0, p.1)).collect()
}
fn read(v: &Value, to: &str) -> Result<Answer, Trouble> {
    let status = &v["responseStatus"];
    let status = status.as_i64().or_else(|| status.as_str()?.parse().ok()).unwrap_or(0);
    if status == 429 || v["quotaFinished"] == Value::Bool(true) {
        return Err(Trouble::Spent);
    }
    let data = &v["responseData"];
    let from = data["detectedLanguage"].as_str().unwrap_or_default();
    // It says so itself when both languages are the same one.
    if from.split('-').next() == Some(to) || status == 403 && v["responseDetails"].as_str().is_some_and(|d| d.contains("DISTINCT LANGUAGES")) {
        return Ok(Answer::Same);
    }
    let text = data["translatedText"].as_str().filter(|_| status == 200).ok_or(Trouble::Failed)?;
    if text.starts_with("MYMEMORY WARNING") {
        return Err(Trouble::Spent);
    }
    Ok(Answer::Lines(text.lines().map(|l| l.trim().to_owned()).collect()))
}

async fn ask(api: &ApiClient, text: &str, from: &str, to: &str) -> Result<Answer, Trouble> {
    let pair = format!("{from}|{to}");
    let url = reqwest::Url::parse_with_params("https://api.mymemory.translated.net/get", [("q", text), ("langpair", &pair)]).map_err(|_| Trouble::Failed)?;
    let bytes = api.get_public_bytes(url.as_str(), &[("User-Agent", "Mozilla/5.0")]).await;
    let bytes = bytes.map_err(|e| if matches!(e, crate::SpotifyError::Status { status: 429, .. }) { Trouble::Spent } else { Trouble::Failed })?;
    read(&serde_json::from_slice(&bytes).map_err(|_| Trouble::Failed)?, to)
}

/// `lines` in the language `to` ("en"), each in its place, and what went wrong on the way. Empty where
/// there is nothing to say, and none at all when no line is in another language. `from` is the
/// language of the song when it is known.
pub async fn translate(api: &ApiClient, lines: &[String], from: Option<&str>, to: &str) -> (Vec<String>, Option<Trouble>) {
    let mut known: HashMap<&str, String> = HashMap::new();
    let mut trouble = None;
    let mut same = false;
    'all: for (from, parcel) in parcels(lines, from, to) {
        if same && from == "autodetect" {
            continue;
        }
        match ask(api, &parcel.join("\n"), from, to).await {
            Ok(Answer::Same) => same |= from == "autodetect",
            Ok(Answer::Lines(said)) if said.len() == parcel.len() => known.extend(parcel.into_iter().zip(said)),
            // Lines were joined, and nobody knows which. One at a time they can't be.
            Ok(Answer::Lines(_)) => {
                for line in parcel {
                    match ask(api, line, from, to).await {
                        Ok(Answer::Lines(said)) => {
                            known.insert(line, said.join(" "));
                        }
                        Ok(Answer::Same) => (),
                        Err(e) => {
                            trouble = Some(e);
                            break 'all;
                        }
                    }
                }
            }
            Err(e) => {
                trouble = Some(e);
                break;
            }
        }
    }
    if known.is_empty() {
        return (Vec::new(), trouble);
    }
    let said = |l: &String| known.get(l.trim()).filter(|t| !t.eq_ignore_ascii_case(l.trim())).cloned().unwrap_or_default();
    (lines.iter().map(said).collect(), trouble)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lines_go_once_and_fit() {
        let long = "la ".repeat(100);
        let lines: Vec<String> = ["One line", "♪", "One line", &long, &long, "and more", &"no ".repeat(80)].map(String::from).to_vec();
        let p = parcels(&lines, None, "de");
        assert_eq!(p.iter().map(|p| p.1.len()).collect::<Vec<_>>(), [3, 1]);
        assert!(p.iter().all(|p| p.1.join("\n").len() <= MOST));
    }
    #[test]
    fn a_song_in_two_languages_is_translated_where_it_is_foreign() {
        let lines = ["Hey, look at me", "비가 오는 밤", "Oh 너와 나", "Hey, look at me", "Dance"].map(String::from);
        let both = vec![("ko", vec!["비가 오는 밤", "Oh 너와 나"]), ("autodetect", vec!["Hey, look at me", "Dance"])];
        assert_eq!(parcels(&lines, None, "en"), both);
        assert_eq!(parcels(&lines, Some("ko"), "en"), both);
        // Told to be English, only the rest is asked for.
        assert_eq!(parcels(&lines, Some("en"), "en"), both[..1]);
        assert_eq!(parcels(&lines, None, "ko"), both[1..]);
        let line = |l: &str, song, to| parcels(&[l.to_owned()], song, to).first().map(|p| p.0.to_owned());
        assert_eq!(line("夜の雨", None, "en").as_deref(), Some("ja"));
        assert_eq!(line("夜雨", None, "en").as_deref(), Some("zh-CN"));
        assert_eq!(line("Ніч і дощ", Some("uk"), "ru").as_deref(), Some("uk"));
        assert_eq!(line("Ночь", None, "ru"), None);
        assert_eq!(line("La lluvia", Some("es"), "en").as_deref(), Some("es"));
    }
    #[test]
    fn answers_are_understood() {
        let ok = json!({"responseData": {"translatedText": "The cat\nThe rain", "detectedLanguage": "es"}, "quotaFinished": false, "responseStatus": 200});
        assert_eq!(read(&ok, "en"), Ok(Answer::Lines(vec!["The cat".into(), "The rain".into()])));
        assert_eq!(read(&ok, "es"), Ok(Answer::Same));
        let same = json!({"responseData": {"translatedText": "PLEASE SELECT TWO DISTINCT LANGUAGES"}, "responseDetails": "PLEASE SELECT TWO DISTINCT LANGUAGES", "responseStatus": "403"});
        assert_eq!(read(&same, "en"), Ok(Answer::Same));
        let spent = json!({"responseData": {"translatedText": "MYMEMORY WARNING: YOU USED ALL AVAILABLE FREE TRANSLATIONS FOR TODAY."}, "responseStatus": 429});
        assert_eq!(read(&spent, "en"), Err(Trouble::Spent));
        assert_eq!(read(&json!({}), "en"), Err(Trouble::Failed));
    }
    #[tokio::test]
    #[ignore = "asks MyMemory"]
    async fn live_mixed_song() {
        let lines = ["Look at the moon", "오늘 밤 비가 내려요", "나는 길을 걸어요"].map(String::from);
        let (said, trouble) = translate(&ApiClient::new(""), &lines, None, "en").await;
        println!("{said:?} {trouble:?}");
        assert!(trouble == Some(Trouble::Spent) || said[0].is_empty() && !said[1].is_empty() && !said[2].is_empty());
    }
}
