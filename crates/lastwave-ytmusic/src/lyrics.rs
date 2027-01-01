//! Lyrics: YouTube Music's time-synced ones (only its Android app gets those), LastWave's
//! catalogue, LRCLIB's, and YouTube Music's plain ones as the last resort.

use anyhow::Result;
use lastwave_core::lyrics::{self, LyricLine, Lyrics, LyricsQuery};
use serde_json::{Value, json};

use crate::{
    innertube::{ClientKind, InnerTube},
    parse::{TRACK, find, list, text},
    watch,
};

/// LastWave's own lyrics catalogue, which speaks LRCLIB's API.
const LASTWAVE: &str = "https://clashgram.org/api";
const LASTWAVE_AGENT: &str = "SmoothDeskEXT (https://github.com/Not-RK/SmoothDeskEXT)";

pub(crate) async fn lyrics(api: &InnerTube, http: &reqwest::Client, query: &LyricsQuery<'_>) -> Result<Option<Lyrics>> {
    let mut plain: Option<Lyrics> = None;
    if let Some(video) = query.uri.strip_prefix(TRACK) {
        match youtube(api, video).await {
            Ok(Some(found)) if found.synced => return Ok(Some(found)),
            Ok(Some(found)) => plain = Some(found),
            Ok(None) => {}
            Err(err) => tracing::debug!("YouTube Music lyrics: {err:#}"),
        }
    }
    // Timed lines are what the pill sings. When YouTube Music has none, the LastWave catalogue
    // comes first (it has more songs than LRCLIB), then LRCLIB; any plain text is kept only
    // as the last resort.
    match lastwave(http, query).await {
        Ok(Some(found)) if found.synced => return Ok(Some(found)),
        Ok(Some(found)) if plain.is_none() => plain = Some(found),
        Ok(_) => {}
        Err(err) => tracing::debug!("LastWave lyrics: {err:#}"),
    }
    match lyrics::lrclib(http, query).await {
        Ok(Some(found)) if found.synced => return Ok(Some(found)),
        Ok(Some(found)) if plain.is_none() => plain = Some(found),
        Ok(_) => {}
        Err(err) => tracing::debug!("LRCLIB lyrics: {err:#}"),
    }
    Ok(plain)
}

async fn youtube(api: &InnerTube, video: &str) -> Result<Option<Lyrics>> {
    let watch = watch::next(api, Some(video), None).await?;
    let Some(browse_id) = watch.lyrics else { return Ok(None) };
    let body = json!({ "browseId": browse_id });
    // The Android client gets the timed lines only when asked anonymously: account cookies
    // and their signature make YouTube Music turn the request down.
    match api.call_as_anonymous(ClientKind::Android, "browse", body.clone()).await {
        Ok(page) => {
            if let Some(lyrics) = parse_timed(&page) {
                return Ok(Some(lyrics));
            }
        }
        Err(err) => tracing::debug!("time-synced lyrics: {err:#}"),
    }
    Ok(parse_plain(&api.call("browse", body).await?))
}

/// Lyrics from the LastWave catalogue: an exact lookup first, then a search by title and
/// artist when the catalogue doesn't know the exact track.
async fn lastwave(http: &reqwest::Client, query: &LyricsQuery<'_>) -> Result<Option<Lyrics>> {
    let duration = (query.duration_ms / 1000).to_string();
    let response = http
        .get(format!("{LASTWAVE}/get"))
        .header(reqwest::header::USER_AGENT, LASTWAVE_AGENT)
        .query(&[
            ("track_name", query.title),
            ("artist_name", query.artist),
            ("album_name", query.album),
            ("duration", duration.as_str()),
        ])
        .send()
        .await?;
    if response.status().is_success() {
        let body: Value = response.json().await?;
        if let Some(found) = from_lrclib(&body) {
            return Ok(Some(found));
        }
    }
    let text = format!("{} {}", query.title.trim(), query.artist.trim());
    let response = http
        .get(format!("{LASTWAVE}/search"))
        .header(reqwest::header::USER_AGENT, LASTWAVE_AGENT)
        .query(&[("q", text.trim())])
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(None);
    }
    let found: Vec<Value> = response.json().await?;
    let all: Vec<Lyrics> = found.iter().filter_map(from_lrclib).collect();
    let synced = all.iter().find(|l| l.synced).cloned();
    Ok(synced.or_else(|| all.into_iter().next()))
}

/// An LRCLIB-style answer (`syncedLyrics` / `plainLyrics`), which the LastWave catalogue gives.
fn from_lrclib(body: &Value) -> Option<Lyrics> {
    let provider = "LastWave".to_owned();
    if let Some(lrc) = body["syncedLyrics"].as_str() {
        let lines = lyrics::parse_lrc(lrc);
        if !lines.is_empty() {
            return Some(Lyrics { synced: true, lines, provider });
        }
    }
    let lines: Vec<LyricLine> = body["plainLyrics"]
        .as_str()?
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| LyricLine { start_ms: 0, text: line.to_owned() })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics { synced: false, lines, provider })
}

fn parse_timed(page: &Value) -> Option<Lyrics> {
    let data = find(page, "timedLyricsModel")?.get("lyricsData")?;
    let lines: Vec<LyricLine> = list(&data["timedLyricsData"])
        .iter()
        .filter_map(|line| {
            let start = &line["cueRange"]["startTimeMilliseconds"];
            let start_ms = start.as_str().and_then(|s| s.parse().ok()).or(start.as_u64().map(|n| n as u32))?;
            Some(LyricLine { start_ms, text: line["lyricLine"].as_str()?.to_owned() })
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics { synced: true, lines, provider: provider(data["sourceMessage"].as_str().unwrap_or_default()) })
}

fn parse_plain(page: &Value) -> Option<Lyrics> {
    let shelf = find(page, "musicDescriptionShelfRenderer")?;
    let body = text(&shelf["description"]);
    if body.trim().is_empty() {
        return None;
    }
    let lines =
        body.lines().map(|line| LyricLine { start_ms: 0, text: line.trim_end_matches('\r').to_owned() }).collect();
    Some(Lyrics { synced: false, lines, provider: provider(&text(&shelf["footer"])) })
}

/// `Source: LyricFind` → `LyricFind`.
fn provider(source: &str) -> String {
    let name = source.strip_prefix("Source:").unwrap_or(source).trim();
    if name.is_empty() { "YouTube Music".into() } else { name.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Value {
        let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn parses_time_synced_lyrics() {
        let lyrics = parse_timed(&fixture("lyrics_timed")).unwrap();
        assert!(lyrics.synced);
        assert_eq!(lyrics.provider, "LyricFind");
        assert_eq!(lyrics.lines[1].text, "Ayy");
        assert_eq!(lyrics.lines[1].start_ms, 15_200);
        assert!(lyrics.lines.windows(2).all(|w| w[0].start_ms <= w[1].start_ms));
    }

    #[test]
    fn parses_plain_lyrics() {
        let lyrics = parse_plain(&fixture("lyrics_plain")).unwrap();
        assert!(!lyrics.synced);
        assert_eq!(lyrics.provider, "LyricFind");
        assert_eq!(lyrics.lines[0].text, "Ayy");
        assert!(lyrics.lines.iter().all(|line| !line.text.ends_with('\r')));
    }

    #[test]
    fn no_lyrics_is_none() {
        assert!(parse_plain(&fixture("lyrics_none")).is_none());
        assert!(parse_timed(&fixture("lyrics_none")).is_none());
    }

    #[test]
    fn reads_a_lastwave_answer() {
        let body = json!({
            "syncedLyrics": "[00:01.50]Hello\n[00:04.00]World",
            "plainLyrics": "Hello\nWorld",
        });
        let lyrics = from_lrclib(&body).unwrap();
        assert!(lyrics.synced);
        assert_eq!(lyrics.provider, "LastWave");
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[0].start_ms, 1_500);
        assert_eq!(lyrics.lines[1].text, "World");

        let plain = from_lrclib(&json!({ "plainLyrics": "One\n\nTwo" })).unwrap();
        assert!(!plain.synced);
        assert_eq!(plain.lines.len(), 2);
        assert!(from_lrclib(&json!({})).is_none());
    }
}
