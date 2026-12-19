//! The emotes of 7TV, BetterTTV and FrankerFaceZ: words that the chat writes as text and that viewers of those
//! extensions see as pictures. Each list is read from its public API, global and per channel; a list that does not
//! arrive just leaves its words as text.
//!
//! - 7TV: https://7tv.io/v3/emote-sets/global and https://7tv.io/v3/users/twitch/{id}
//! - BetterTTV: https://api.betterttv.net/3/cached/emotes/global and /3/cached/users/twitch/{id}
//! - FrankerFaceZ, through BetterTTV's cache: /3/cached/frankerfacez/emotes/global and /users/twitch/{id}
//!
//! Every picture address is built here from an id that was checked, on hosts that the page's CSP allows.

use futures_util::future::join3;
use serde::Deserialize;
use std::collections::HashMap;

/// One emote: its picture, and whether it sits on top of the emote before it (a "zero-width" emote, such as a hat).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emote {
    pub url: String,
    pub overlay: bool,
}

/// Emotes by the word that shows them.
#[derive(Clone, Debug, Default)]
pub struct Emotes(HashMap<String, Emote>);

impl Emotes {
    pub fn get(&self, word: &str) -> Option<&Emote> {
        self.0.get(word)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Every word, in order, for Tab completion.
    pub fn words(&self) -> Vec<String> {
        let mut words: Vec<String> = self.0.keys().cloned().collect();
        words.sort_unstable();
        words
    }

    /// One set from several, where an earlier one wins a word that two share.
    pub fn layered(sets: impl IntoIterator<Item = Emotes>) -> Self {
        let mut all = HashMap::new();
        for set in sets {
            for (word, emote) in set.0 {
                all.entry(word).or_insert(emote);
            }
        }
        Self(all)
    }

    fn from_pairs(pairs: impl IntoIterator<Item = (String, Emote)>) -> Self {
        let mut all = HashMap::new();
        for (word, emote) in pairs {
            all.entry(word).or_insert(emote);
        }
        Self(all)
    }
}

/// The global emotes of the three services. 7TV wins a word that two share, then BetterTTV, then FrankerFaceZ.
pub async fn global(http: &reqwest::Client) -> Emotes {
    let (seven, better, franker) = join3(
        get(http, "https://7tv.io/v3/emote-sets/global"),
        get(http, "https://api.betterttv.net/3/cached/emotes/global"),
        get(http, "https://api.betterttv.net/3/cached/frankerfacez/emotes/global"),
    )
    .await;
    Emotes::layered([
        seven.map(|set: SevenSet| seven_tv(set.emotes)).unwrap_or_default(),
        better.map(better_ttv).unwrap_or_default(),
        franker.map(franker_face_z).unwrap_or_default(),
    ])
}

/// The emotes of one channel, by its Twitch user id. A channel that a service does not know has none there.
pub async fn channel(http: &reqwest::Client, twitch_id: &str) -> Emotes {
    if !twitch_id.bytes().all(|b| b.is_ascii_digit()) {
        return Emotes::default();
    }
    let (seven, better, franker) = join3(
        get(http, &format!("https://7tv.io/v3/users/twitch/{twitch_id}")),
        get(http, &format!("https://api.betterttv.net/3/cached/users/twitch/{twitch_id}")),
        get(http, &format!("https://api.betterttv.net/3/cached/frankerfacez/users/twitch/{twitch_id}")),
    )
    .await;
    Emotes::layered([
        seven.map(|user: SevenUser| seven_tv(user.emote_set.map(|set| set.emotes).unwrap_or_default())).unwrap_or_default(),
        better.map(|user: BetterUser| better_ttv(user.channel_emotes.into_iter().chain(user.shared_emotes).collect())).unwrap_or_default(),
        franker.map(franker_face_z).unwrap_or_default(),
    ])
}

/// A list from a service, or None when it did not arrive whole.
async fn get<T: for<'de> Deserialize<'de>>(http: &reqwest::Client, url: &str) -> Option<T> {
    let response = http.get(url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json().await.ok()
}

/// True for an id that can sit in an address as is.
fn plain(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// A word that an emote can stand for: no spaces, not too long.
fn word(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && !name.chars().any(char::is_whitespace)
}

// 7TV

#[derive(Deserialize)]
struct SevenUser {
    emote_set: Option<SevenSet>,
}

#[derive(Deserialize)]
struct SevenSet {
    #[serde(default)]
    emotes: Vec<SevenEmote>,
}

#[derive(Deserialize)]
struct SevenEmote {
    id: String,
    /// The word in this set, which may differ from the emote's own name.
    name: String,
    data: Option<SevenData>,
}

#[derive(Deserialize)]
struct SevenData {
    #[serde(default)]
    flags: u32,
}

/// 7TV marks an emote that sits on top of the one before it with this flag.
const SEVEN_ZERO_WIDTH: u32 = 1 << 8;

fn seven_tv(emotes: Vec<SevenEmote>) -> Emotes {
    Emotes::from_pairs(emotes.into_iter().filter(|emote| plain(&emote.id) && word(&emote.name)).map(|emote| {
        let overlay = emote.data.is_some_and(|data| data.flags & SEVEN_ZERO_WIDTH != 0);
        (emote.name, Emote { url: format!("https://cdn.7tv.app/emote/{}/2x.webp", emote.id), overlay })
    }))
}

// BetterTTV

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BetterUser {
    #[serde(default)]
    channel_emotes: Vec<BetterEmote>,
    #[serde(default)]
    shared_emotes: Vec<BetterEmote>,
}

#[derive(Deserialize)]
struct BetterEmote {
    id: String,
    code: String,
    /// Text modifiers such as `w!`, which change the next emote instead of showing a picture.
    #[serde(default)]
    modifier: bool,
}

/// BetterTTV's hats and masks: its API does not mark them, so every client keeps this list.
const BETTER_ZERO_WIDTH: [&str; 8] = ["SoSnowy", "IceCold", "SantaHat", "TopHat", "ReinDeer", "CandyCane", "cvMask", "cvHazmat"];

fn better_ttv(emotes: Vec<BetterEmote>) -> Emotes {
    Emotes::from_pairs(emotes.into_iter().filter(|emote| !emote.modifier && plain(&emote.id) && word(&emote.code)).map(|emote| {
        let overlay = BETTER_ZERO_WIDTH.contains(&emote.code.as_str());
        (emote.code, Emote { url: format!("https://cdn.betterttv.net/emote/{}/2x.webp", emote.id), overlay })
    }))
}

// FrankerFaceZ

#[derive(Deserialize)]
struct FrankerEmote {
    code: String,
    #[serde(default)]
    images: HashMap<String, Option<String>>,
}

/// The pictures of FrankerFaceZ that BetterTTV's cache serves. The rest of the address is checked character by character.
const FRANKER_CDN: &str = "https://cdn.betterttv.net/frankerfacez_emote/";

fn franker_face_z(emotes: Vec<FrankerEmote>) -> Emotes {
    Emotes::from_pairs(emotes.into_iter().filter(|emote| word(&emote.code)).filter_map(|emote| {
        let url = ["2x", "1x"].iter().find_map(|size| emote.images.get(*size).cloned().flatten())?;
        let rest = url.strip_prefix(FRANKER_CDN)?;
        let safe = !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'/');
        safe.then_some((emote.code, Emote { url, overlay: false }))
    }))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Emotes of 7TV whose id is their word, for tests of other modules.
    pub(crate) fn sample(words: &[(&str, bool)]) -> Emotes {
        Emotes::from_pairs(words.iter().map(|&(word, overlay)| {
            (word.to_owned(), Emote { url: format!("https://cdn.7tv.app/emote/{word}/2x.webp"), overlay })
        }))
    }

    #[test]
    fn seven_tv_reads_the_word_of_the_set_and_its_hats() {
        let set: SevenSet = serde_json::from_str(
            r#"{ "emotes": [
                { "id": "01FNEXWQJG000FZADBM40VPG4E", "name": "peepoClap", "data": { "flags": 0, "animated": true } },
                { "id": "01FHPDFPMG000DWASEV07BSCYM", "name": "SteerR", "data": { "flags": 256 } },
                { "id": "../evil", "name": "Bad", "data": { "flags": 0 } }
            ] }"#,
        )
        .unwrap();
        let emotes = seven_tv(set.emotes);
        assert_eq!(emotes.len(), 2);
        assert_eq!(emotes.get("peepoClap").unwrap().url, "https://cdn.7tv.app/emote/01FNEXWQJG000FZADBM40VPG4E/2x.webp");
        assert!(emotes.get("SteerR").unwrap().overlay);
        assert!(emotes.get("Bad").is_none());
    }

    #[test]
    fn better_ttv_leaves_out_modifiers() {
        let list: Vec<BetterEmote> = serde_json::from_str(
            r#"[ { "id": "54fa8f1401e468494b85b537", "code": ":tf:", "imageType": "png", "animated": false, "modifier": false },
                 { "id": "5e76d338d6581c3724c0f0b2", "code": "cvHazmat", "modifier": false },
                 { "id": "60b83f0bf8b3f62601c3b9a2", "code": "w!", "modifier": true } ]"#,
        )
        .unwrap();
        let emotes = better_ttv(list);
        assert_eq!(emotes.get(":tf:").unwrap().url, "https://cdn.betterttv.net/emote/54fa8f1401e468494b85b537/2x.webp");
        assert!(emotes.get("cvHazmat").unwrap().overlay);
        assert!(emotes.get("w!").is_none());
    }

    #[test]
    fn franker_face_z_keeps_only_its_cdn() {
        let list: Vec<FrankerEmote> = serde_json::from_str(
            r#"[ { "code": "WideHard", "images": { "1x": "https://cdn.betterttv.net/frankerfacez_emote/246878/1",
                     "2x": "https://cdn.betterttv.net/frankerfacez_emote/246878/2", "4x": null } },
                 { "code": "Elsewhere", "images": { "2x": "https://evil.example/x.png" } } ]"#,
        )
        .unwrap();
        let emotes = franker_face_z(list);
        assert_eq!(emotes.get("WideHard").unwrap().url, "https://cdn.betterttv.net/frankerfacez_emote/246878/2");
        assert!(emotes.get("Elsewhere").is_none());
    }

    #[test]
    fn an_earlier_set_wins_a_shared_word() {
        let channel = Emotes::from_pairs([("Clap".to_owned(), Emote { url: "channel".into(), overlay: false })]);
        let global = Emotes::from_pairs([
            ("Clap".to_owned(), Emote { url: "global".into(), overlay: false }),
            ("pog".to_owned(), Emote { url: "global".into(), overlay: false }),
        ]);
        let both = Emotes::layered([channel, global]);
        assert_eq!(both.get("Clap").unwrap().url, "channel");
        assert_eq!(both.len(), 2);
    }
}
