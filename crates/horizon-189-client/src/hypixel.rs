//! Reading Hypixel's chat lines: the end of a game (AutoGG), requests the
//! player can answer in one press (Request Popups), and kills the player
//! made (Kill Sound). Only plain text is read; nothing is sent from here.

/// Lines Hypixel prints once a game ends, after trimming. Player chat never
/// starts this way: it starts with a rank or a name and a colon.
const GAME_END: [&str; 8] = [
    "1st Killer - ",
    "1st Place - ",
    "Winner: ",
    "Winners: ",
    "Winning Team: ",
    "Winning Team - ",
    "WINNER!",
    "Reward Summary",
];

/// Whether this line marks a finished game.
pub fn game_ended(line: &str) -> bool {
    let line = line.trim();
    GAME_END.iter().any(|start| line.starts_with(start)) || line.ends_with(" WINNER!")
}

/// What a request asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Party,
    Friend,
    Guild,
    Duel,
}

/// A request the player can answer: who, and the commands that answer it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub kind: Kind,
    pub from: String,
    pub accept: String,
    pub deny: Option<String>,
}

impl Request {
    pub fn title(&self) -> String {
        match self.kind {
            Kind::Party => format!("{} invited you to their party", self.from),
            Kind::Friend => format!("Friend request from {}", self.from),
            Kind::Guild => format!("{} invited you to their guild", self.from),
            Kind::Duel => format!("{} wants to duel", self.from),
        }
    }
}

/// A username: the last word, without a rank in brackets.
fn name_before(text: &str) -> Option<String> {
    let word = text.trim().rsplit(' ').next()?;
    let ok = (1..=16).contains(&word.len())
        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    ok.then(|| word.to_owned())
}

/// A party, friend, guild or duel request in this line.
pub fn request(line: &str) -> Option<Request> {
    let line = line.trim().trim_start_matches('-').trim();
    let make = |kind, from: String, accept: String, deny: Option<String>| {
        Some(Request {
            kind,
            from,
            accept,
            deny,
        })
    };
    if let Some(rest) = line.strip_prefix("Friend request from ") {
        let from = name_before(rest.split(' ').find(|w| !w.starts_with('['))?)?;
        let (accept, deny) = (
            format!("/friend accept {from}"),
            format!("/friend deny {from}"),
        );
        return make(Kind::Friend, from, accept, Some(deny));
    }
    if let Some((who, _)) = line.split_once(" has invited you to join their party!") {
        let from = name_before(who)?;
        let accept = format!("/party accept {from}");
        return make(Kind::Party, from, accept, None);
    }
    if let Some((who, _)) = line.split_once(" has invited you to join their guild") {
        let from = name_before(who)?;
        let accept = format!("/guild accept {from}");
        return make(Kind::Guild, from, accept, None);
    }
    if let Some((who, rest)) = line.split_once(" has invited you to ")
        && rest.contains("Duel")
    {
        let from = name_before(who)?;
        let accept = format!("/duel accept {from}");
        return make(Kind::Duel, from, accept, None);
    }
    None
}

/// Whether this line reports a kill the player made: Hypixel's death
/// messages name the killer last ("A was knocked into the void by B.").
pub fn killed_by_me(line: &str, me: &str) -> bool {
    if me.is_empty() {
        return false;
    }
    let line = line.trim();
    let Some(at) = line.find(&format!(" by {me}")) else {
        return false;
    };
    let after = &line[at + 4 + me.len()..];
    let ends_name = after
        .chars()
        .next()
        .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
    let starts_with_me = line
        .split(' ')
        .next()
        .is_some_and(|first| first.trim_start_matches('[') == me);
    ends_name && !starts_with_me && !line.contains(':')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_end_lines() {
        assert!(game_ended(
            "                1st Killer - [MVP+] Someone - 7"
        ));
        assert!(game_ended("Winner: Bob"));
        assert!(game_ended("                     Reward Summary"));
        assert!(game_ended("                   Someone WINNER!"));
        assert!(!game_ended("[VIP] Someone: Winner: me"));
        assert!(!game_ended("gg"));
    }

    #[test]
    fn requests_parse_with_ranks() {
        let party = request("[MVP+] Technoblade has invited you to join their party!").unwrap();
        assert_eq!(party.kind, Kind::Party);
        assert_eq!(party.accept, "/party accept Technoblade");
        let friend = request("Friend request from [VIP] Bob_123").unwrap();
        assert_eq!(friend.from, "Bob_123");
        assert_eq!(friend.deny.as_deref(), Some("/friend deny Bob_123"));
        let duel = request("Steve has invited you to Classic Duels!").unwrap();
        assert_eq!(duel.accept, "/duel accept Steve");
        let guild = request("[MVP] Alex has invited you to join their guild, Cool!").unwrap();
        assert_eq!(guild.kind, Kind::Guild);
        assert_eq!(
            request("Bob: has invited you to join their party! lol"),
            None
        );
        assert_eq!(request("hello"), None);
    }

    #[test]
    fn kills_are_ours_only() {
        assert!(killed_by_me(
            "Steve was knocked into the void by Bob.",
            "Bob"
        ));
        assert!(killed_by_me("Steve was killed by Bob. FINAL KILL!", "Bob"));
        assert!(!killed_by_me("Bob was killed by Steve.", "Bob"));
        assert!(!killed_by_me("Steve was killed by Bobby.", "Bob"));
        assert!(!killed_by_me("[VIP] Steve: killed by Bob lol", "Bob"));
    }
}
