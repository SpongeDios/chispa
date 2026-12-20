//! One chat message as the webview draws it: the author, the badges, and the message in parts (text, emotes and
//! mentions). Every address in it was built from an id that was checked: Twitch's CDN for its badges and emotes, and
//! the CDNs of `crate::emotes` for the emotes of 7TV, BetterTTV and FrankerFaceZ.

use super::helix::Badges;
use crate::emotes::Emotes;
use serde::{Deserialize, Serialize};

/// The `channel.chat.message` event, with only the fields Chispa uses.
/// https://dev.twitch.tv/docs/eventsub/reference/chat/
#[derive(Debug, Deserialize)]
pub struct ChatEvent {
    pub message_id: String,
    pub chatter_user_login: String,
    pub chatter_user_name: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub badges: Vec<BadgeRef>,
    pub message: Message,
    /// Present when the message answers another one.
    #[serde(default)]
    pub reply: Option<ReplyRef>,
}

#[derive(Debug, Deserialize)]
pub struct ReplyRef {
    pub parent_message_id: String,
    #[serde(default)]
    pub parent_message_body: String,
    pub parent_user_login: String,
    pub parent_user_name: String,
}

#[derive(Debug, Deserialize)]
pub struct BadgeRef {
    pub set_id: String,
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub text: String,
    #[serde(default)]
    pub fragments: Vec<Fragment>,
}

#[derive(Debug, Deserialize)]
pub struct Fragment {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub text: String,
    pub emote: Option<EmoteRef>,
    pub mention: Option<MentionRef>,
    #[serde(default)]
    pub gif: Option<GifRef>,
}

/// A GIF a subscriber sent from Twitch's GIF keyboard. `url` is used whole: Twitch asks not to change it.
#[derive(Debug, Deserialize)]
pub struct GifRef {
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct EmoteRef {
    pub id: String,
    #[serde(default)]
    pub format: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct MentionRef {
    pub user_login: String,
}

/// The pictures of one channel: its badges, and the emotes of other services that its chat uses.
#[derive(Default)]
pub struct Pictures {
    pub badges: Badges,
    pub emotes: Emotes,
}

/// What the webview receives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatLine {
    pub id: String,
    pub login: String,
    pub display_name: String,
    /// `#rrggbb`, or empty when the person never chose one.
    pub color: String,
    pub badges: Vec<BadgeView>,
    pub parts: Vec<Part>,
    /// A `/me` message.
    pub action: bool,
    /// The message this one answers.
    pub reply: Option<ReplyView>,
}

/// The message a line answers: who wrote it and what it said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplyView {
    pub id: String,
    pub login: String,
    pub display_name: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BadgeView {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Part {
    Text { text: String },
    /// `overlay`: the emote sits on top of the one before it.
    Emote { text: String, url: String, overlay: bool },
    Mention { text: String, login: String },
    /// A GIF from GIPHY; `text` is its title, such as `[The L Word GIF by SHOWTIME]`.
    Gif { text: String, url: String },
}

/// The address of a GIF when it is a GIPHY address over https, the only kind the page may show.
fn gif_url(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    let giphy = host == "giphy.com" || host.strip_suffix(".giphy.com").is_some_and(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    let clean = !url.bytes().any(|b| b.is_ascii_whitespace() || b == b'"' || b == b'\'' || b == b'\\');
    (giphy && clean).then(|| url.to_owned())
}

/// The picture of a Twitch emote, animated when it has an animated form. None for an id that is not plain.
/// Template: https://static-cdn.jtvnw.net/emoticons/v2/{id}/{format}/{theme_mode}/{scale}
pub fn emote_url(id: &str, formats: &[String]) -> Option<String> {
    let plain = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    plain.then(|| {
        let format = if formats.iter().any(|f| f == "animated") { "animated" } else { "static" };
        format!("https://static-cdn.jtvnw.net/emoticons/v2/{id}/{format}/dark/2.0")
    })
}

/// A color the page can use as is: `#` and six hexadecimal digits, or nothing.
fn safe_color(color: &str) -> String {
    let ok = color.len() == 7 && color.starts_with('#') && color[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if ok { color.to_owned() } else { String::new() }
}

/// The markers of a `/me` message: `\u{1}ACTION ` before the text and `\u{1}` after it.
const ACTION_START: &str = "\u{1}ACTION ";

impl ChatLine {
    /// The line of an event. Words of the text that are emotes of `emotes` become those emotes.
    pub fn from_event(event: ChatEvent, badges: &Badges, emotes: &Emotes) -> Self {
        let action = event.message.text.starts_with(ACTION_START);
        let mut parts: Vec<Part> = if event.message.fragments.is_empty() {
            vec![Part::Text { text: event.message.text }]
        } else {
            event.message.fragments.into_iter().map(part).collect()
        };
        if action {
            strip_action(&mut parts);
        }
        let reply = event.reply.map(|parent| ReplyView {
            id: parent.parent_message_id,
            login: parent.parent_user_login,
            display_name: parent.parent_user_name,
            text: parent.parent_message_body,
        });
        if let Some(parent) = &reply {
            strip_reply_mention(&mut parts, &parent.login);
        }
        if emotes.len() > 0 {
            parts = parts.into_iter().flat_map(|part| with_emotes(part, emotes)).collect();
        }
        Self {
            id: event.message_id,
            login: event.chatter_user_login,
            display_name: event.chatter_user_name,
            color: safe_color(&event.color),
            badges: event
                .badges
                .iter()
                .filter_map(|badge| badges.get(&badge.set_id, &badge.id))
                .map(|badge| BadgeView { title: badge.title.clone(), url: badge.url.clone() })
                .collect(),
            parts,
            action,
            reply,
        }
    }
}

/// Twitch writes `@name ` before an answer to `name`. The line shows whom it answers above the text, so the mention
/// goes.
fn strip_reply_mention(parts: &mut Vec<Part>, parent_login: &str) {
    if !matches!(parts.first(), Some(Part::Mention { login, .. }) if login.eq_ignore_ascii_case(parent_login)) {
        return;
    }
    parts.remove(0);
    if let Some(Part::Text { text }) = parts.first_mut() {
        *text = text.trim_start().to_owned();
        if text.is_empty() {
            parts.remove(0);
        }
    }
}

fn part(fragment: Fragment) -> Part {
    match (fragment.kind.as_str(), fragment.emote, fragment.mention) {
        ("emote", Some(emote), _) => match emote_url(&emote.id, &emote.format) {
            Some(url) => Part::Emote { text: fragment.text, url, overlay: false },
            None => Part::Text { text: fragment.text },
        },
        ("mention", _, Some(mention)) => Part::Mention { text: fragment.text, login: mention.user_login },
        ("gif", _, _) => match fragment.gif.as_ref().and_then(|gif| gif_url(&gif.url)) {
            Some(url) => Part::Gif { text: fragment.text, url },
            None => Part::Text { text: fragment.text },
        },
        // Text, cheermotes and anything newer read as text.
        _ => Part::Text { text: fragment.text },
    }
}

/// Splits a text part at the words that are emotes. Spaces stay in the text around them.
fn with_emotes(part: Part, emotes: &Emotes) -> Vec<Part> {
    let Part::Text { text } = part else { return vec![part] };
    let mut parts = Vec::new();
    let mut plain = String::new();
    for (index, piece) in text.split(' ').enumerate() {
        if index > 0 {
            plain.push(' ');
        }
        match emotes.get(piece) {
            Some(emote) => {
                if !plain.is_empty() {
                    parts.push(Part::Text { text: std::mem::take(&mut plain) });
                }
                parts.push(Part::Emote { text: piece.to_owned(), url: emote.url.clone(), overlay: emote.overlay });
            }
            None => plain.push_str(piece),
        }
    }
    if !plain.is_empty() {
        parts.push(Part::Text { text: plain });
    }
    parts
}

fn strip_action(parts: &mut [Part]) {
    if let Some(Part::Text { text }) = parts.first_mut() {
        *text = text.trim_start_matches(ACTION_START).to_owned();
    }
    if let Some(Part::Text { text }) = parts.last_mut() {
        *text = text.trim_end_matches('\u{1}').to_owned();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A `channel.chat.message` event built from the fields of Twitch's reference, with an emote and a mention.
    /// Replace it with a captured real event once stage 1 runs against Twitch.
    pub(crate) const EVENT: &str = r##"{
        "broadcaster_user_id": "1971641", "broadcaster_user_login": "streamer", "broadcaster_user_name": "streamer",
        "chatter_user_id": "4145994", "chatter_user_login": "viewer32", "chatter_user_name": "viewer32",
        "message_id": "cc106a89-1814-919d-454c-f4f2f970aae7",
        "message": { "text": "Hola Kappa @chispa_fan", "fragments": [
            { "type": "text", "text": "Hola ", "cheermote": null, "emote": null, "mention": null },
            { "type": "emote", "text": "Kappa", "cheermote": null,
              "emote": { "id": "25", "emote_set_id": "0", "owner_id": "0", "format": ["static"] }, "mention": null },
            { "type": "text", "text": " ", "cheermote": null, "emote": null, "mention": null },
            { "type": "mention", "text": "@chispa_fan", "cheermote": null, "emote": null,
              "mention": { "user_id": "1", "user_name": "Chispa_Fan", "user_login": "chispa_fan" } }
        ] },
        "color": "#00FF7F",
        "badges": [ { "set_id": "vip", "id": "1", "info": "" }, { "set_id": "unknown", "id": "9", "info": "" } ],
        "message_type": "text", "cheer": null, "reply": null, "channel_points_custom_reward_id": null,
        "source_broadcaster_user_id": null, "source_broadcaster_user_login": null, "source_broadcaster_user_name": null,
        "source_message_id": null, "source_badges": null
    }"##;

    fn badges() -> Badges {
        let mut badges = Badges::default();
        badges
            .add(r#"{"data":[{"set_id":"vip","versions":[{"id":"1","title":"VIP","image_url_2x":"https://static-cdn.jtvnw.net/badges/v1/vip/2"}]}]}"#)
            .unwrap();
        badges
    }

    #[test]
    fn an_event_becomes_a_line_in_parts() {
        let line = ChatLine::from_event(serde_json::from_str(EVENT).unwrap(), &badges(), &Emotes::default());
        assert_eq!(line.display_name, "viewer32");
        assert_eq!(line.color, "#00FF7F");
        assert_eq!(line.badges, vec![BadgeView { title: "VIP".into(), url: "https://static-cdn.jtvnw.net/badges/v1/vip/2".into() }]);
        assert_eq!(line.parts.len(), 4);
        assert_eq!(line.parts[1], Part::Emote { text: "Kappa".into(), url: "https://static-cdn.jtvnw.net/emoticons/v2/25/static/dark/2.0".into(), overlay: false });
        assert_eq!(line.parts[3], Part::Mention { text: "@chispa_fan".into(), login: "chispa_fan".into() });
        assert!(!line.action);
    }

    #[test]
    fn an_animated_emote_moves() {
        assert_eq!(
            emote_url("emotesv2_abc", &["animated".into(), "static".into()]).unwrap(),
            "https://static-cdn.jtvnw.net/emoticons/v2/emotesv2_abc/animated/dark/2.0"
        );
        assert_eq!(emote_url("../evil", &[]), None);
    }

    #[test]
    fn a_me_message_loses_its_markers() {
        let event = r#"{"message_id":"1","chatter_user_login":"a","chatter_user_name":"A","color":"",
            "message":{"text":"\u0001ACTION baila\u0001","fragments":[{"type":"text","text":"\u0001ACTION baila\u0001"}]}}"#;
        let line = ChatLine::from_event(serde_json::from_str(event).unwrap(), &Badges::default(), &Emotes::default());
        assert!(line.action);
        assert_eq!(line.parts, vec![Part::Text { text: "baila".into() }]);
    }

    #[test]
    fn words_of_other_services_become_their_emotes() {
        let emotes = crate::emotes::tests::sample(&[("Clap", false), ("PETPET", true)]);
        let event = r#"{"message_id":"1","chatter_user_login":"a","chatter_user_name":"A","color":"",
            "message":{"text":"pog Clap PETPET  Clapping Clap","fragments":[{"type":"text","text":"pog Clap PETPET  Clapping Clap"}]}}"#;
        let line = ChatLine::from_event(serde_json::from_str(event).unwrap(), &Badges::default(), &emotes);
        let emote = |text: &str, overlay| Part::Emote { text: text.into(), url: format!("https://cdn.7tv.app/emote/{text}/2x.webp"), overlay };
        assert_eq!(
            line.parts,
            vec![
                Part::Text { text: "pog ".into() },
                emote("Clap", false),
                Part::Text { text: " ".into() },
                emote("PETPET", true),
                Part::Text { text: "  Clapping ".into() },
                emote("Clap", false),
            ]
        );
    }

    #[test]
    fn an_answer_says_whom_it_answers_without_repeating_the_mention() {
        let event = r#"{"message_id":"2","chatter_user_login":"b","chatter_user_name":"B","color":"",
            "message":{"text":"@Luna_Dev claro que sí","fragments":[
                {"type":"mention","text":"@Luna_Dev","mention":{"user_id":"1","user_name":"Luna_Dev","user_login":"luna_dev"}},
                {"type":"text","text":" claro que sí"}]},
            "reply":{"parent_message_id":"abc-1","parent_message_body":"¿vienes mañana?","parent_user_id":"1",
                "parent_user_name":"Luna_Dev","parent_user_login":"luna_dev","thread_message_id":"abc-1",
                "thread_user_id":"1","thread_user_name":"Luna_Dev","thread_user_login":"luna_dev"}}"#;
        let line = ChatLine::from_event(serde_json::from_str(event).unwrap(), &Badges::default(), &Emotes::default());
        assert_eq!(line.parts, vec![Part::Text { text: "claro que sí".into() }]);
        let reply = line.reply.unwrap();
        assert_eq!((reply.id.as_str(), reply.login.as_str(), reply.text.as_str()), ("abc-1", "luna_dev", "¿vienes mañana?"));
    }

    /// The title and address come from a real GIF read in a channel's chat; the fragment follows Twitch's reference.
    #[test]
    fn a_gif_shows_as_a_gif_and_any_other_address_as_its_title() {
        let url = "https://media3.giphy.com/media/1Yd70DhNIgWbNVfhvI/giphy.gif?cid=095d7a5d19yvzfpy5p9m4wo1ae87br8dp4bczphl6imiycmv&ep=v1_gifs_search&rid=giphy.gif&ct=g";
        let event = |address: &str| {
            format!(
                r#"{{"message_id":"3","chatter_user_login":"c","chatter_user_name":"C","color":"",
                "message":{{"text":"[The L Word GIF by SHOWTIME]","fragments":[{{"type":"gif","text":"[The L Word GIF by SHOWTIME]",
                "cheermote":null,"emote":null,"mention":null,"gif":{{"id":"1Yd70DhNIgWbNVfhvI","url":"{address}"}}}}]}}}}"#
            )
        };
        let line = |address: &str| ChatLine::from_event(serde_json::from_str(&event(address)).unwrap(), &Badges::default(), &Emotes::default());
        assert_eq!(line(url).parts, vec![Part::Gif { text: "[The L Word GIF by SHOWTIME]".into(), url: url.into() }]);
        for other in ["http://media3.giphy.com/a.gif", "https://evil.example/giphy.com/a.gif", "https://giphy.com.evil.example/a.gif", "https://a b.giphy.com/x"] {
            assert_eq!(line(other).parts, vec![Part::Text { text: "[The L Word GIF by SHOWTIME]".into() }], "{other}");
        }
    }

    #[test]
    fn a_fragment_without_text_still_reads() {
        let event = r#"{"message_id":"4","chatter_user_login":"d","chatter_user_name":"D","color":"",
            "message":{"text":"","fragments":[{"type":"something_new"}]}}"#;
        let line = ChatLine::from_event(serde_json::from_str(event).unwrap(), &Badges::default(), &Emotes::default());
        assert_eq!(line.parts, vec![Part::Text { text: String::new() }]);
    }

    #[test]
    fn a_color_that_is_not_a_color_is_dropped() {
        assert_eq!(safe_color("#a1B2c3"), "#a1B2c3");
        assert_eq!(safe_color("red;background:url(x)"), "");
        assert_eq!(safe_color(""), "");
    }
}
