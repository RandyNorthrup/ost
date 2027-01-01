// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! How a meeting participant is shown while the meeting hides attendees'
//! names (TASK-0642; Teams' meetingCapability.maskIdentitiesForRole and
//! each participant's isIdentityMasked / nonMaskedDisplayName).
//!
//! The one place OST decides it. Everything the meeting's views get about
//! a person passes through here on its way to the window: the roster, the
//! meeting chat (its messages, members, typing and pop-outs), captions,
//! RTT, the transcript and attendance as JSON (`scrub`), and the lookups
//! by identity (photos, profile and hover cards, a chat with them) as a
//! question (`identity_hidden`). A view added later gets what these give
//! it, so it is masked by construction.
//!
//! - A person the roster marks masked is "Attendee", with no identity
//!   behind it: their MRI becomes an opaque token ("masked:…", the same
//!   for the same person all session, so their messages still group),
//!   and no photo, profile, hover card or chat is looked up for it. An
//!   organizer or presenter, whom the roster gives the real name, sees
//!   "Attendee (name)" and keeps the identity.
//! - For an attendee, someone not (or no longer) in the roster is
//!   "Attendee" in the meeting's views too: the roster can't vouch that
//!   they may be named.
//! - Their real names are taken out of everything else in those views'
//!   text (mentions, chat events, previews), as whole words.
//! - You are always yourself.
//!
//! The meeting's masking is set on the Qt thread whenever the roster or
//! the meeting's capabilities change, and kept for its chat for the rest
//! of the session after the call ends.

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::sync::{LazyLock, Mutex};

/// The prefix of the token that stands for a hidden identity.
pub(crate) const TOKEN: &str = "masked:";

/// How a person the meeting masks is shown.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Masked {
    pub name: String,
    /// Their identity (MRI, photo, card) may still show: an organizer or
    /// presenter given their real name.
    pub identity_shown: bool,
}

/// The meeting's masking as last known.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Mask {
    /// The meeting hides attendees' identities.
    pub active: bool,
    /// You're an attendee (not an organizer or presenter).
    pub viewer_attendee: bool,
    /// Your own identity (canonical).
    pub me: String,
    /// The meeting's chat thread.
    pub thread: String,
    /// The roster's people (canonical id): Some when the meeting masks them.
    pub people: HashMap<String, Option<Masked>>,
    /// The real names of the people whose identity is hidden (taken out
    /// of the views' text).
    pub hidden_names: Vec<String>,
    /// "Attendee" in the app's language.
    pub attendee: String,
    /// The names (lower case) of the roster's people shown as they are,
    /// you among them: a name with no identity beside it (the chat list's
    /// last sender) is shown only when it is one of these.
    pub named: Vec<String>,
    /// Made from a roster (yourself alone counts): one made from none says
    /// nothing about the meeting's people or your role in it.
    #[serde(default)]
    pub from_roster: bool,
    /// The names of people only a participant list names (no roster entry
    /// yet: an attendee's view hides them by default, [`Mask::hide`]):
    /// taken out of the text an attendee sees, as hidden names are, but not
    /// a hidden person's name: kept on ([`learned`]) only until a roster
    /// update shows that name (TASK-0901, Codex).
    #[serde(default)]
    pub listed_names: Vec<String>,
    /// The real names the roster gave you for people it masks (shown as
    /// "Attendee (name)"), by canonical id: should you lose the right to
    /// them while one of them is out of the roster, their entry is hidden
    /// and the name taken out of the text (learned; Codex).
    #[serde(default)]
    pub revealed: HashMap<String, String>,
    /// Every name the roster gave each person (canonical id: their shown
    /// name, the name beside a hidden identity, the real name given you),
    /// every form it had: whoever a later masking ([`learned`]) or a
    /// union ([`union`]) hides, by the roster or by the attendee fallback
    /// ([`Mask::hide`]), has these taken out of the text (Codex). A mask
    /// kept before this was (no map) knows its shown names only without
    /// whose they are: a union takes any it no longer shows out of the
    /// text (the strict side).
    #[serde(default)]
    pub names_by_id: HashMap<String, Vec<String>>,
    /// Every name a participant list gave someone it alone names
    /// ([`Mask::listed_names`]), by person, bounded as names_by_id: what
    /// bounds listed_names, and for nothing else (names the roster shows
    /// leave listed_names by their own rule). A mask kept before this was
    /// has its listed names without whose they are: they stay, the strict
    /// side.
    #[serde(default)]
    pub listed_by_id: HashMap<String, Vec<String>>,
    /// The meeting's post in its chat (a channel meeting's message id), when
    /// it has one: a channel's meetings share its thread, so what is kept
    /// for one is kept under the thread and its post (empty: the thread
    /// alone, a meeting with a chat of its own, or a post not known).
    #[serde(default)]
    pub post: String,
}

/// An identity's own part, as the meeting's views compare people: the
/// part after the last colon, lower case, without dashes ("8:orgid:AB-C"
/// and "8:teamsvisitor:abc" are the same person).
pub(crate) fn canon(id: &str) -> String {
    let v = id.to_ascii_lowercase();
    v.rsplit(':').next().unwrap_or("").replace('-', "")
}

/// The token for a hidden identity: stable for the session, and not
/// linkable to the person (a keyed hash with a key made at startup).
pub(crate) fn token(id: &str) -> String {
    static KEY: LazyLock<std::collections::hash_map::RandomState> =
        LazyLock::new(std::collections::hash_map::RandomState::new);
    format!("{TOKEN}{:016x}", KEY.hash_one(canon(id)))
}

/// The people behind `ids`, chosen in a view that shows a hidden person
/// under their token: each token as the one of `members` it stands for.
/// None when one of them stands for nobody there.
pub(crate) fn people_behind(ids: Vec<String>, members: &[String]) -> Option<Vec<String>> {
    ids.into_iter()
        .map(|id| {
            if id.starts_with(TOKEN) {
                members.iter().find(|m| token(m) == id).cloned()
            } else {
                Some(id)
            }
        })
        .collect()
}

/// The mask from the roster as the backend makes it (JSON objects: id,
/// name, role, identity_masked, unmasked_name), whether the meeting masks
/// identities, your MRI and the meeting's chat thread. `attendee` and
/// `attendee_of` are the translated labels ("Attendee", "Attendee (%1)").
pub(crate) fn mask_of(
    active: bool,
    roster: &[Value],
    me: &str,
    thread: &str,
    attendee: &str,
    attendee_of: &str,
) -> Mask {
    let me = canon(me);
    // A meeting that doesn't hide names masks no one: nothing to keep (so
    // the masking changes only when the meeting's does, not with every
    // roster update).
    if !active {
        return Mask {
            me,
            attendee: attendee.to_string(),
            ..Mask::default()
        };
    }
    let mut people = HashMap::new();
    let mut hidden_names = Vec::new();
    let mut listed_names = Vec::new();
    let mut named = Vec::new();
    let mut revealed = HashMap::new();
    let mut names_by_id: HashMap<String, Vec<String>> = HashMap::new();
    let mut listed_by_id: HashMap<String, Vec<String>> = HashMap::new();
    let mut viewer_attendee = true;
    for p in roster {
        let id = canon(p["id"].as_str().unwrap_or_default());
        if id.is_empty() {
            continue;
        }
        let masked = p["identity_masked"].as_bool().unwrap_or(false);
        // Someone only a participant list names: the list doesn't say
        // whether their identity is hidden, so they get no entry (an
        // attendee's view hides them by default, Mask::hide) and their name
        // isn't one the roster shows, until a roster update names them
        // (TASK-0901, Codex). Their name is kept for the text alone: a shown
        // person's message naming them is masked too (Codex).
        if id != me && !masked && p["listed_only"].as_bool() == Some(true) {
            if let Some(n) = p["name"].as_str().filter(|n| !n.is_empty()) {
                listed_names.push(n.to_string());
                note_name(&mut listed_by_id, &id, n);
            }
            continue;
        }
        // (Their names, whose they are: Mask::names_by_id; the real one
        // first, so it holds the place a rename can't take, not the
        // generic name beside a hidden identity: Codex.)
        for n in [p["unmasked_name"].as_str(), p["name"].as_str()]
            .into_iter()
            .flatten()
            .filter(|n| !n.is_empty())
        {
            note_name(&mut names_by_id, &id, n);
        }
        if (id == me || !masked)
            && let Some(n) = p["name"].as_str().filter(|n| !n.is_empty())
        {
            named.push(fold(n));
        }
        if id == me {
            let role = p["role"].as_str().unwrap_or_default().to_ascii_lowercase();
            viewer_attendee =
                !(role == "organizer" || role == "presenter" || role == "coorganizer");
            continue;
        }
        let real = p["unmasked_name"].as_str().filter(|n| !n.is_empty());
        let entry = masked.then(|| match real {
            Some(n) => {
                revealed.insert(id.clone(), n.to_string());
                Masked {
                    name: attendee_of.replace("%1", n),
                    identity_shown: true,
                }
            }
            None => {
                if let Some(n) = p["name"].as_str() {
                    hidden_names.push(n.to_string());
                }
                Masked {
                    name: attendee.to_string(),
                    identity_shown: false,
                }
            }
        });
        people.insert(id, entry);
    }
    Mask {
        active,
        viewer_attendee,
        me,
        thread: thread.to_string(),
        people,
        hidden_names,
        attendee: attendee.to_string(),
        named,
        from_roster: !roster.is_empty(),
        listed_names,
        names_by_id,
        listed_by_id,
        revealed,
        post: String::new(),
    }
}

/// `now` with what the meeting taught `before` (Codex): people who have
/// left stay masked as they were, and their names stay out of the text
/// (a message that names someone hidden stays masked after they leave).
/// A mask made from no roster keeps `before` whole: it knows nothing new.
/// Demoted (an organizer or presenter now an attendee), the real names
/// given you go for those who have left too: hidden as anyone masked. A
/// real name given you for anyone whose identity is now hidden, present or
/// gone, is kept only to take out of the text (Codex).
fn learned(before: Mask, mut now: Mask) -> Mask {
    if !now.from_roster {
        return before;
    }
    let demoted = now.viewer_attendee && !before.viewer_attendee;
    let known = known_names(&before);
    for (id, entry) in before.people {
        if now.people.contains_key(&id) {
            continue;
        }
        let entry = match entry {
            Some(m) if demoted && m.identity_shown => Some(Masked {
                name: now.attendee.clone(),
                identity_shown: false,
            }),
            e => {
                if let Some(n) = before.revealed.get(&id) {
                    now.revealed.insert(id.clone(), n.clone());
                }
                e
            }
        };
        now.people.insert(id, entry);
    }
    // Anyone whose real name you were given and whose identity is now
    // hidden (you were demoted, or the roster no longer gives it), still
    // in the meeting or gone: that name is taken out of the text (Codex).
    // (And any name the roster gave someone it showed then and hides now,
    // or who is hidden now by the attendee fallback; Codex.)
    for (id, n, _) in known {
        if hidden_now(&now, &id) && !now.hidden_names.contains(&n) && !now.named.contains(&fold(&n))
        {
            now.hidden_names.push(n);
        }
    }
    // (Each person's names as known before, then the new ones.)
    let (names, dropped) = noted_after(before.names_by_id, std::mem::take(&mut now.names_by_id));
    now.names_by_id = names;
    let (listed, dropped_listed) =
        noted_after(before.listed_by_id, std::mem::take(&mut now.listed_by_id));
    now.listed_by_id = listed;
    // (Not a name the roster now shows as it is: someone made a presenter,
    // Codex.)
    for name in before.hidden_names {
        if !now.hidden_names.contains(&name) && !now.named.contains(&fold(&name)) {
            now.hidden_names.push(name);
        }
    }
    // Someone only a list named, gone from it or still only listed: their
    // name stays out of the text until the roster shows it (then it is
    // theirs to show, or a shown person's of the same name: Codex).
    for name in before.listed_names {
        if !now.listed_names.contains(&name) && !now.named.contains(&fold(&name)) {
            now.listed_names.push(name);
        }
    }
    forget_dropped(&mut now, &dropped, &dropped_listed);
    now
}

/// `mask` with the real names given you before (`shown`: by person, as
/// [`note_name`] keeps them; a pre-join's while you were a presenter)
/// learned as a joined call's masking learns them ([`learned`] with them
/// as the names it knew): each whose person `mask` now hides goes out of
/// the text, every form of it (TASK-0901, Codex). They are noted for their
/// person ahead of `mask`'s own, so a real first name keeps its place
/// ahead of the generic one a hidden person's roster entry now gives
/// (Codex security review).
pub(crate) fn learn_names_shown(mask: Mask, shown: &HashMap<String, Vec<String>>) -> Mask {
    if !mask.from_roster || shown.is_empty() {
        return mask;
    }
    let mut names_by_id = HashMap::new();
    for (id, names) in shown {
        for n in names {
            note_name(&mut names_by_id, &canon(id), n);
        }
    }
    let before = Mask {
        names_by_id,
        ..Mask::default()
    };
    learned(before, mask)
}

/// The names `people` (id, name) give the joined call's people in
/// `thread`, noted before anything filters or drops them: a participant
/// list's answer (its names, real ones included, for people a newer
/// update named meanwhile too, and before a list for an attendee loses
/// its real names), and an update's before a demotion drops its real
/// names. The call's masking learns them as the pre-join's are learned
/// ([`learn_names_shown`], in [`set`]): each whose person it hides goes
/// out of the text (Codex). True when a name was new: the call's views
/// are to be masked again.
pub(crate) fn note_call_names<'a>(
    thread: &str,
    people: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> bool {
    if thread.is_empty() {
        return false;
    }
    let mut s = state();
    if !s
        .call_names
        .as_ref()
        .is_some_and(|(t, _)| t.eq_ignore_ascii_case(thread))
    {
        s.call_names = Some((thread.to_string(), HashMap::new()));
    }
    let Some((_, names)) = s.call_names.as_mut() else {
        return false;
    };
    let mut new = false;
    for (id, n) in people {
        let id = canon(id);
        if n.is_empty() || id.is_empty() || names.get(&id).is_some_and(|l| l.iter().any(|x| x == n))
        {
            continue;
        }
        note_name(names, &id, n);
        new = true;
    }
    new
}

/// A person's names to note before anything drops them, the real one
/// first ([`note_name`]'s first place): their real name given you, then
/// the name beside it unless it is the generic one of a hidden identity.
pub(crate) fn names_given<'a>(
    unmasked: Option<&'a str>,
    name: &'a str,
    identity_masked: bool,
) -> impl Iterator<Item = &'a str> {
    unmasked
        .into_iter()
        .chain((!identity_masked).then_some(name))
        .filter(|n| !n.is_empty())
}

/// The most names kept for one person ([`Mask::names_by_id`]). (Someone
/// first seen hidden, whose real name you're given only later, as a new
/// presenter, has the generic name first: only their own further renames
/// could then push their first real name out, so they'd show no one's
/// but their own.)
const NAMES_KEPT: usize = 16;

/// `name` noted for person `id` in `names` (each form once), the only
/// place a name is added. At most [`NAMES_KEPT`] a person: when full, the
/// first known for them (as a rule the real one) and the latest stay, the
/// second-oldest goes, so someone renaming themselves over and over can
/// push out only their own earlier made-up names, never somebody else's
/// (Codex security review). The name that went, if one did.
pub(crate) fn note_name(
    names: &mut HashMap<String, Vec<String>>,
    id: &str,
    name: &str,
) -> Option<String> {
    let list = names.entry(id.to_string()).or_default();
    if list.iter().any(|n| n == name) {
        return None;
    }
    let dropped = (list.len() >= NAMES_KEPT).then(|| list.remove(1));
    list.push(name.to_string());
    dropped
}

/// `newer`'s names noted after `older`'s, person by person (so each
/// person's first name stays first); and the names that went.
fn noted_after(
    mut older: HashMap<String, Vec<String>>,
    newer: HashMap<String, Vec<String>>,
) -> (HashMap<String, Vec<String>>, Vec<String>) {
    let mut dropped = Vec::new();
    for (id, names) in newer {
        for n in names {
            dropped.extend(note_name(&mut older, &id, &n));
        }
    }
    (older, dropped)
}

/// The names [`note_name`] let go of out of the lists the text is
/// scrubbed by too, so neither grows more than the names by person do
/// (Codex security review): `dropped` (names_by_id's) out of hidden_names
/// unless someone `m` still knows has that name, or it is a real name
/// given you or a listed one; `dropped_listed` (listed_by_id's) out of
/// listed_names unless another listed person still has it.
fn forget_dropped(m: &mut Mask, dropped: &[String], dropped_listed: &[String]) {
    let has =
        |by: &HashMap<String, Vec<String>>, f: &str| by.values().flatten().any(|x| fold(x) == f);
    let hidden: Vec<String> = dropped
        .iter()
        .map(|n| fold(n))
        .filter(|f| {
            !(has(&m.names_by_id, f.as_str())
                || m.revealed.values().any(|x| fold(x) == *f)
                || m.listed_names.iter().any(|x| fold(x) == *f))
        })
        .collect();
    let listed: Vec<String> = dropped_listed
        .iter()
        .map(|n| fold(n))
        .filter(|f| !has(&m.listed_by_id, f.as_str()))
        .collect();
    let_go(&mut m.hidden_names, &hidden);
    let_go(&mut m.listed_names, &listed);
}

/// `list` without the names `gone` (folded).
fn let_go(list: &mut Vec<String>, gone: &[String]) {
    if !gone.is_empty() {
        list.retain(|n| !gone.contains(&fold(n)));
    }
}

/// A mask read from the kept file: each person's names cut to
/// [`NAMES_KEPT`] as [`note_name`] keeps them (a file written before the
/// bound can hold more), and those that went out of hidden_names too.
fn bounded(mut m: Mask) -> Mask {
    if m.names_by_id
        .values()
        .chain(m.listed_by_id.values())
        .all(|v| v.len() <= NAMES_KEPT)
    {
        return m;
    }
    let (names, dropped) = noted_after(HashMap::new(), std::mem::take(&mut m.names_by_id));
    m.names_by_id = names;
    let (listed, dropped_listed) = noted_after(HashMap::new(), std::mem::take(&mut m.listed_by_id));
    m.listed_by_id = listed;
    forget_dropped(&mut m, &dropped, &dropped_listed);
    m
}

/// Every name `m` knows for someone: whose it is, the name, and whether
/// it is a real name given you ([`Mask::revealed`]) or the roster's
/// ([`Mask::names_by_id`]).
fn known_names(m: &Mask) -> Vec<(String, String, bool)> {
    let mut out: Vec<(String, String, bool)> = m
        .revealed
        .iter()
        .map(|(id, n)| (id.clone(), n.clone(), true))
        .collect();
    for (id, names) in &m.names_by_id {
        out.extend(names.iter().map(|n| (id.clone(), n.clone(), false)));
    }
    out
}

/// Whether `m` hides `id`'s identity (by the roster, or by the attendee
/// fallback for someone it doesn't list).
fn hidden_now(m: &Mask, id: &str) -> bool {
    m.hide(id).is_some_and(|x| !x.identity_shown)
}

/// Whether `s` names a person: an MRI ("8:…") or a masked token.
fn person_id(s: &str) -> bool {
    s.starts_with("8:") || s.starts_with(TOKEN)
}

/// An object's people under keys not named as identities (a live call's
/// "initiator", a share's "presenter", a shared file's "by", an event's
/// "actor"): each key and the MRI it holds.
fn other_people(map: &serde_json::Map<String, Value>) -> Vec<(String, String)> {
    map.iter()
        .filter(|(k, v)| !id_key(k) && v.as_str().is_some_and(person_id))
        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
        .collect()
}

/// The keys that may hold a person's identity in the views' JSON.
fn id_key(k: &str) -> bool {
    let k = k.to_ascii_lowercase();
    k == "id"
        || k == "mri"
        || k == "oid"
        || k.ends_with("mri")
        || k.ends_with("_id")
        || k.ends_with("userid")
}

/// Whether an object's one identity (`ids`) also owns its generic name
/// keys ("name", "sender"...): not the person a bot's message was sent for
/// (`on_behalf_of_mri`), whose message's sender is the bot (Codex).
fn alone_id(ids: &[(String, String)]) -> bool {
    ids.len() == 1 && ids[0].0 != "on_behalf_of_mri"
}

/// The keys that hold the name for the identity under `id_key` in the
/// same object ("sender_mri" → "sender", "sender_name").
fn name_keys(id_key: &str, alone: bool) -> Vec<String> {
    let lower = id_key.to_ascii_lowercase();
    let stem_len = ["_mri", "mri", "_id", "id", "oid"]
        .iter()
        .find(|s| lower.ends_with(*s))
        .map_or(id_key.len(), |s| id_key.len() - s.len());
    let stem = &id_key[..stem_len];
    let mut keys = Vec::new();
    if !stem.is_empty() {
        keys.push(stem.to_string());
        keys.push(format!("{stem}_name"));
        keys.push(format!("{stem}Name"));
        keys.push(format!("{stem}DisplayName"));
    }
    if stem.is_empty() || alone {
        for k in [
            "name",
            "display_name",
            "displayName",
            "sender",
            "sender_name",
            "senderName",
        ] {
            keys.push(k.to_string());
        }
    }
    keys
}

/// The keys that describe the person whose identity is in the same
/// object: emptied when that identity is hidden.
const DETAIL_KEYS: [&str; 18] = [
    "mail",
    "sender_mail",
    "email",
    "upn",
    "userPrincipalName",
    "user_principal_name",
    "jobTitle",
    "job_title",
    "department",
    "phone",
    "photo",
    "photo_url",
    "avatar",
    "initials",
    "short_name",
    "givenName",
    // (A Calls history participant's: Codex security review.)
    "given",
    "surname",
];

impl Mask {
    /// How `mri` shows in one of the meeting's views: Some when the
    /// meeting masks them, None to show them as they are.
    /// Whether `v`, under identity key `k`, is a person: an MRI, or a
    /// roster person's bare object id under an "…mri" key (an msGraph
    /// activity's attributedToActor gives one; an app's id isn't a person;
    /// Codex: the name fields' audit).
    fn person_under(&self, k: &str, v: &str) -> bool {
        person_id(v)
            || (k.to_ascii_lowercase().ends_with("mri")
                && v.len() == 36
                && v.matches('-').count() == 4
                && v.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
                && self.people.contains_key(&canon(v)))
    }

    pub(crate) fn hide(&self, mri: &str) -> Option<Masked> {
        if !self.active {
            return None;
        }
        if mri.starts_with(TOKEN) {
            return Some(Masked {
                name: self.attendee.clone(),
                identity_shown: false,
            });
        }
        let id = canon(mri);
        if id.is_empty() || id == self.me {
            return None;
        }
        match self.people.get(&id) {
            Some(entry) => entry.clone(),
            None if self.viewer_attendee => Some(Masked {
                name: self.attendee.clone(),
                identity_shown: false,
            }),
            None => None,
        }
    }

    /// Whether `id`'s photo, profile, hover card and chat are refused
    /// anywhere in the app: a masked token, or someone the roster masks
    /// for you (a view outside the meeting can't tell an absent attendee
    /// from anyone else, so only the roster's people).
    pub(crate) fn identity_hidden(&self, id: &str) -> bool {
        id.starts_with(TOKEN)
            || (self.active
                && matches!(
                    self.people.get(&canon(id)),
                    Some(Some(Masked {
                        identity_shown: false,
                        ..
                    }))
                ))
    }

    /// `e[key]`, a name with no identity beside it (the chat list's last
    /// sender, a recap transcript's speaker), shown to an attendee only
    /// when the roster shows that name as it is.
    pub(crate) fn bare_name(&self, e: &mut Value, key: &str) {
        if self.active
            && self.viewer_attendee
            && let Some(n) = e[key].as_str().filter(|n| !n.is_empty())
            && !self.named.contains(&fold(n))
        {
            e[key] = Value::String(self.attendee.clone());
        }
    }

    /// A chat list row's names with no identity (the name fields' audit,
    /// Codex): a row with no topic is named by its last sender, shown as
    /// a bare name; a chat's members' names (`memberNames`, matched by
    /// go-to search) keep only those the roster shows as they are.
    pub(crate) fn row_names(&self, e: &mut Value) {
        if !self.active || !self.viewer_attendee {
            return;
        }
        if e.get("topic").and_then(Value::as_str) == Some("")
            && !e["name"].as_str().unwrap_or_default().starts_with("19:")
        {
            self.bare_name(e, "name");
        }
        if let Some(Value::Array(list)) = e.get_mut("memberNames") {
            list.retain(|n| n.as_str().is_some_and(|n| self.named.contains(&fold(n))));
        }
    }

    /// Whether this mask is for chat `chat_id` (the meeting's thread).
    pub(crate) fn is_for_chat(&self, chat_id: &str) -> bool {
        self.active && !self.thread.is_empty() && self.thread.eq_ignore_ascii_case(chat_id)
    }

    /// `v` (any of the views' JSON) as the meeting allows: each identity
    /// in it ("8:…" under an id key) that the meeting hides becomes a
    /// token, and the name beside it the shown name; then the hidden
    /// people's real names are taken out of all its text. `keep_ids`
    /// leaves the identities themselves (the roster, which the window
    /// acts on by id; photos and cards are refused by id instead).
    pub(crate) fn scrub(&self, v: &mut Value, keep_ids: bool) {
        if !self.active {
            return;
        }
        let mut names = self.hidden_names.clone();
        // (Only an attendee's view hides those only a list names: hide.)
        if self.viewer_attendee {
            names.extend(self.listed_names.iter().cloned());
        }
        self.scrub_ids(v, keep_ids, &mut names);
        // (A one-letter name isn't looked for in text, but a one-character
        // name that isn't ASCII is: a CJK name; Codex.)
        names.retain(|n| {
            !n.is_empty() && *n != self.attendee && (n.chars().count() >= 2 || !n.is_ascii())
        });
        names.sort_by_cached_key(|n| std::cmp::Reverse(read_len(n)));
        names.dedup();
        if !names.is_empty() {
            let mut letters = HashMap::new();
            let text = Text {
                names: &names,
                words: words(&names, &mut letters),
                permitted: &self.named,
                attendee: &self.attendee,
                // (Once for every string: TASK-0903, timed.)
                odd_names: names
                    .iter()
                    .chain(&self.named)
                    .any(|n| !decomposed(n) || n.chars().any(looks_like_another))
                    || names.iter().any(|n| n.chars().any(left_out_mark)),
                letters: letters.into(),
            };
            self.scrub_names(v, &text);
        }
    }

    /// The text pass: hidden names out of every string a view reads, but
    /// not out of a name the meeting shows (a permitted person's own name
    /// field, or a permitted name inside the text: "Ann Smith" stays when
    /// only "Ann" is hidden).
    fn scrub_names(&self, v: &mut Value, text: &Text) {
        match v {
            Value::String(s) => {
                if let Some(out) = text.scrub(s) {
                    *s = out;
                }
            }
            Value::Array(list) => list.iter_mut().for_each(|e| self.scrub_names(e, text)),
            Value::Object(map) => {
                // The name fields beside an identity shown as it is.
                let ids: Vec<(String, String)> = map
                    .iter()
                    .filter(|(k, v)| {
                        id_key(k) && v.as_str().is_some_and(|v| self.person_under(k, v))
                    })
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                    .collect();
                let alone = alone_id(&ids);
                let mut kept: Vec<String> = Vec::new();
                for (k, id) in &ids {
                    if self.hide(id).is_none_or(|m| m.identity_shown) {
                        kept.extend(name_keys(k, alone));
                    }
                }
                for (k, id) in other_people(map) {
                    if self.hide(&id).is_none_or(|m| m.identity_shown) {
                        kept.extend(name_keys(&k, false).into_iter().filter(|nk| *nk != k));
                    }
                }
                // Your own message's edit source stays as you wrote it: an
                // edit starts from it and is saved for everyone, so a masked
                // copy would save the masking (Codex). (It isn't shown.)
                let mine = map.get("mine").and_then(Value::as_bool) == Some(true);
                let card_type = map
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                for (k, e) in map.iter_mut() {
                    // An address or an identity under its key stays as it
                    // is; a container under such a key (a URL preview) is
                    // searched like any other: its title and description
                    // are text (Codex).
                    let leaf = !e.is_object() && !e.is_array();
                    if kept.contains(k)
                        || (operational_key(k) && leaf)
                        || (mine && k == "edit_html")
                        || card_operational(&card_type, k)
                    {
                        continue;
                    }
                    if k == "choices" {
                        scrub_choices(e, |c| self.scrub_names(c, text));
                        continue;
                    }
                    self.scrub_names(e, text);
                }
            }
            _ => {}
        }
    }

    fn scrub_ids(&self, v: &mut Value, keep_ids: bool, names: &mut Vec<String>) {
        match v {
            Value::Array(list) => {
                for e in list {
                    self.scrub_ids(e, keep_ids, names);
                }
            }
            Value::Object(map) => {
                // Messages you sent stay yours (their sender is you; the
                // quote and the rest are still masked).
                let mine = map.get("mine").and_then(Value::as_bool) == Some(true);
                let ids: Vec<(String, String)> = map
                    .iter()
                    .filter(|(k, v)| {
                        id_key(k) && v.as_str().is_some_and(|v| self.person_under(k, v))
                    })
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                    .collect();
                // The person a bot's message was sent for, named with no
                // identity beside it (the service gave none): shown to an
                // attendee only when the roster shows that name (Codex).
                // With one, it's masked by it as any name beside its id.
                if self.viewer_attendee
                    && !ids.iter().any(|(k, _)| k == "on_behalf_of_mri")
                    && let Some(n) = map
                        .get("on_behalf_of")
                        .and_then(Value::as_str)
                        .filter(|n| !n.is_empty())
                    && !self.named.contains(&fold(n))
                {
                    map.insert("on_behalf_of".into(), Value::String(self.attendee.clone()));
                }
                let alone = alone_id(&ids);
                for (k, id) in &ids {
                    if mine && k == "sender_mri" {
                        continue;
                    }
                    let Some(m) = self.hide(id) else { continue };
                    for nk in name_keys(k, alone) {
                        if let Some(Value::String(old)) = map.get(&nk) {
                            if !m.identity_shown && !old.is_empty() && *old != m.name {
                                names.push(old.clone());
                            }
                            map.insert(nk, Value::String(m.name.clone()));
                        }
                    }
                    if !m.identity_shown {
                        for dk in DETAIL_KEYS {
                            if let Some(Value::String(old)) = map.get(dk) {
                                if old.contains('@') {
                                    names.push(old.clone());
                                }
                                map.insert(dk.to_string(), Value::String(String::new()));
                            }
                        }
                        if !keep_ids {
                            map.insert(k.clone(), Value::String(token(id)));
                        }
                    }
                }
                // A person under a key not named as an identity (a live
                // call's initiator, a share's presenter, a shared file's
                // "by", an event's actor): the names beside it under its
                // stem (initiator_name, presenterName, by_name...) are
                // theirs, masked as a name beside its id is; the identity
                // itself becomes a token below (Codex: the name fields'
                // audit, IDENTITY_KEYS).
                // (A chat event whose value is its actor's new name: "Ann
                // changed their display name to Annie".)
                let renamed = map.get("kind").and_then(Value::as_str) == Some("MemberRenamed");
                for (k, id) in other_people(map) {
                    let Some(m) = self.hide(&id) else { continue };
                    let value = (renamed && k == "actor").then(|| "value".to_string());
                    let keys = name_keys(&k, false).into_iter().filter(|nk| *nk != k);
                    for nk in keys.chain(value) {
                        if let Some(Value::String(old)) = map.get(&nk) {
                            if !m.identity_shown && !old.is_empty() && *old != m.name {
                                names.push(old.clone());
                            }
                            map.insert(nk, Value::String(m.name.clone()));
                        }
                    }
                }
                // Names listed beside their identities, one for one
                // ("members" beside "member_mris": a search's chat hit).
                let lists: Vec<(String, Vec<String>)> = map
                    .iter()
                    .filter_map(|(k, v)| {
                        let stem = k.strip_suffix("_mris")?;
                        let ids = v.as_array()?.iter();
                        let ids = ids.map(|i| i.as_str().unwrap_or_default().to_string());
                        Some((format!("{stem}s"), ids.collect()))
                    })
                    .collect();
                for (nk, ids) in lists {
                    let Some(Value::Array(list)) = map.get_mut(&nk) else {
                        continue;
                    };
                    for (e, id) in list.iter_mut().zip(&ids) {
                        let (Value::String(old), Some(m)) = (&*e, self.hide(id)) else {
                            continue;
                        };
                        if !m.identity_shown && !old.is_empty() && *old != m.name {
                            names.push(old.clone());
                        }
                        *e = Value::String(m.name.clone());
                    }
                }
                let card_type = map
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                for (k, e) in map.iter_mut() {
                    if card_operational(&card_type, k) {
                        continue;
                    }
                    if k == "choices" {
                        scrub_choices(e, |c| self.scrub_ids(c, keep_ids, names));
                        continue;
                    }
                    self.scrub_ids(e, keep_ids, names);
                }
            }
            // An identity anywhere else (a chat event's actor and targets):
            // a token when it is hidden.
            Value::String(s) if !keep_ids && person_id(s) => {
                if let Some(m) = self.hide(s)
                    && !m.identity_shown
                    && !s.starts_with(TOKEN)
                {
                    *s = token(s);
                }
            }
            _ => {}
        }
    }
}

/// Every string in `v` with the whole-word occurrences of `names` (and
/// their HTML-escaped forms), ignoring case and accents, replaced by
/// `attendee`.
/// The hidden names to take out of text, the permitted names to leave in
/// it, and what replaces them.
struct Text<'a> {
    names: &'a [String],
    /// The names as the plain pass looks for them ([`words`]).
    words: Vec<Word<'a>>,
    permitted: &'a [String],
    attendee: &'a str,
    /// Whether some name (hidden or permitted) is written in another
    /// canonical form, or has a letter that looks like another: then every
    /// text is matched in full.
    odd_names: bool,
    /// The letters the plain pass has read ([`plain_letter`]): kept for all
    /// of a view's strings, as text repeats them.
    letters: std::cell::RefCell<HashMap<char, char>>,
}

/// A hidden name as the plain pass looks for it: its letters as
/// [`plain_letters`] reads them.
struct Word<'a> {
    name: &'a str,
    /// Which of the names it is.
    nth: usize,
    letters: Vec<char>,
}

/// A hidden name found in a text: which of the names it is, and the bytes it
/// stands on.
type Seen = (usize, (usize, usize));

/// Each of `names` as it is written, and as HTML writes it where that is
/// another way.
fn words<'a>(names: &'a [String], seen: &mut HashMap<char, char>) -> Vec<Word<'a>> {
    let mut words = Vec::with_capacity(names.len());
    for (nth, name) in names.iter().enumerate() {
        let escaped = html_escape(name);
        let mut add = |written: &str| {
            words.push(Word {
                name,
                nth,
                letters: letters_of(written, seen),
            });
        };
        add(name);
        if escaped != *name {
            add(&escaped);
        }
    }
    words
}

impl Text<'_> {
    /// `s` without the hidden names, or None when nothing changes.
    fn scrub(&self, s: &str) -> Option<String> {
        // Addresses stay as they are (a file's URL can hold a name): a
        // whole value that is one, not text that only starts like one
        // ("/ Ann joined", Codex; "/Ann", TASK-1411).
        if operational_value(s)
            && !s.contains(char::is_whitespace)
            && (!s.starts_with('/') || address(&s.chars().collect::<Vec<_>>()))
        {
            return None;
        }
        let original = s;
        let html = s.contains('<') && s.contains('>');
        // Text drawn in another order than it is stored (an explicit bidi
        // override, embedding, isolate or mark, or its character
        // reference) is shown as stored: the order names are looked for in
        // (Codex security review).
        let unbidi = without_bidi(s);
        let s = unbidi.as_deref().unwrap_or(s);
        // Text colours and backgrounds go too: text drawn unseen inside a
        // name (a colour with no alpha, the same as its background, or as
        // the surface the view draws it on, a bubble in some theme, that no
        // HTML here says) is drawn in the view's colours instead, so the
        // text matched is the text shown (Codex security review; TASK-0904).
        let uncoloured = if html { without_colors(s) } else { None };
        let s = uncoloured.as_deref().unwrap_or(s);
        // A name split by markup or written with entities ("Ann&nbsp;Lee",
        // a mention per word: <span>Ann</span>&nbsp;<span>Lee</span>) is
        // found in the text as shown, across tags (Codex).
        // The same in a body without tags that is drawn as rich text: a
        // no-break space, a character reference, a character drawn as
        // nothing, or white space drawn as one space (a run of it, a tab,
        // a line end) inside a name (Codex). (A lone "<" there is text.)
        // Or a name, or the text, written in another canonical form than
        // the other: "é" as one character or as "e" and a mark (Codex
        // security review), or without its accents (TASK-0928).
        // Or letters that look like others, or letters spaced out (TASK-0903),
        // found in the same pass over the characters (timed: no slower than
        // main for plain ASCII text).
        let (mut odd, mut spaced) = (false, false);
        // (The five letters or separators before this one, marks left out:
        // a candidate is a lone letter, a separator, a letter, the same
        // separator and a letter, as "A.n.n"; "need a second" isn't one.)
        let mut last = [' '; 5];
        for c in s.chars() {
            // (ASCII has no mark and no look-alike: only its control
            // characters are odd, white space other than a space among
            // them, and NUL and the like, drawn as nothing.)
            if c.is_ascii() {
                odd = c.is_ascii_control();
            } else {
                odd =
                    invisible(c) || c.is_whitespace() || left_out_mark(c) || looks_like_another(c);
                if !odd && mark(c) {
                    continue;
                }
            }
            // (An odd character is enough: the text is matched in full.)
            if odd {
                break;
            }
            spaced = spaced
                || (c.is_alphanumeric()
                    && !last[0].is_alphanumeric()
                    && last[1].is_alphanumeric()
                    && LETTER_SEPARATORS.contains(&last[2])
                    && last[3].is_alphanumeric()
                    && last[4] == last[2]);
            last = [last[1], last[2], last[3], last[4], c];
        }
        let drawn_differently = odd
            || self.odd_names
            || s.contains(['&', '\u{a0}'])
            || s.contains("  ")
            || !decomposed(s)
            || (spaced && spaced_letters(s));
        let mut out = if html || drawn_differently {
            self.full_pass(s, html)
        } else {
            self.plain_pass(s)
        };
        // Text with a "<" and a ">" is read as HTML above, where a name
        // between them is a tag's and stays; but the same text may be drawn
        // as plain text (a caption, a chat list's row: "x <Ann Lee> hi").
        // So the names go from between them too, whatever the field is
        // drawn as (the strict side: an attribute's value that holds a
        // hidden name loses it), all but what makes a real tag one: its
        // element name and attribute names, as the sanitizer writes them (a
        // hidden "Li" leaves the lists' <li> alone), and a value that is an
        // address (a link: as addresses elsewhere, operational_value).
        if html {
            out = map_tag_text(&out, |t| {
                let mut done = String::with_capacity(t.len());
                let mut from = 0;
                for (a, z) in tag_kept_spans(t).into_iter().chain([(t.len(), t.len())]) {
                    done.push_str(&self.scrub_tag_piece(&t[from..a]));
                    done.push_str(&t[a..z]);
                    from = z;
                }
                done
            });
        }
        (out != original).then_some(out)
    }

    /// `piece` (some of a tag's inside, no address in it) without the
    /// hidden names, read as plain text.
    fn scrub_tag_piece(&self, piece: &str) -> String {
        // (Read as shown only when it could be drawn otherwise than it is
        // written: most tags are plain ASCII words.)
        let plain = piece.is_ascii()
            && !piece.contains('&')
            && !piece.contains("  ")
            && !piece.bytes().any(|b| b.is_ascii_control());
        if plain && !self.odd_names {
            self.plain_pass(piece)
        } else {
            self.full_pass(piece, false)
        }
    }

    /// `text` (HTML with `tags`) without the hidden names, read as it is
    /// shown ([`across_html`]) and, piece by piece between its tags, as it is
    /// written. Both are looked for in the text as it came, and the longest
    /// name goes first however it is spelled: "Nick" isn't taken out of
    /// "<b>Nick</b> Moss" before that is found (TASK-1411, Codex).
    fn full_pass(&self, text: &str, tags: bool) -> String {
        let seen = if tags {
            let mut seen = self.mentions(text);
            for (at, piece) in html_texts(text) {
                let hits = self.hits(piece).into_iter();
                seen.extend(hits.map(|(nth, (a, z))| (nth, (at + a, at + z))));
            }
            seen
        } else {
            self.hits(text)
        };
        across_html(text, self.names, self.permitted, self.attendee, tags, &seen)
    }

    /// The mentions in `html` (`<span class="mention">` or `"mention-me"`, as
    /// the sanitizer writes them) of a hidden person, whatever the name's
    /// length or the text around it (no word edges in CJK; Codex): each whose
    /// whole text is one of the hidden names (looks_alike, may_be), unless it
    /// is a permitted name just as it is written: a hidden "Zoë" stays hidden
    /// beside a "Zoe" shown (TASK-0928).
    fn mentions(&self, html: &str) -> Vec<Seen> {
        let mut seen = Vec::new();
        let mut from = 0;
        while let Some(at) = html[from..].find("<span class=\"mention") {
            let at = from + at;
            let Some(open_end) = html[at..].find('>').map(|e| at + e + 1) else {
                break;
            };
            let Some(close) = html[open_end..].find("</span>").map(|c| open_end + c) else {
                break;
            };
            let inner = &html[open_end..close];
            let shown = decoded(inner);
            let shown = shown.trim();
            if !inner.contains('<')
                && let Some(nth) = self
                    .names
                    .iter()
                    .position(|n| looks_alike(n, shown) && may_be(n, shown))
                && !self.permitted.contains(&fold(shown))
            {
                seen.push((nth, (open_end, close)));
            }
            from = close;
        }
        seen
    }

    /// `text` as it is written without the hidden names, read without case or
    /// accents ([`plain_letters`]), except inside a permitted name as it is
    /// written ([`written_as`]).
    fn plain_pass(&self, text: &str) -> String {
        let mut read = self.letters.borrow_mut();
        let mut out = text.to_string();
        let mut letters = plain_letters(&out, &mut read);
        for word in &self.words {
            let hits = self.word_hits(word, &out, &letters, &mut read);
            if !hits.is_empty() {
                out = replaced(&out, &hits, self.attendee);
                letters = plain_letters(&out, &mut read);
            }
        }
        out
    }

    /// Where the plain pass finds each hidden name in `text`, a name inside a
    /// longer one too.
    fn hits(&self, text: &str) -> Vec<Seen> {
        let mut read = self.letters.borrow_mut();
        let letters = plain_letters(text, &mut read);
        let mut seen = Vec::new();
        for word in &self.words {
            let hits = self.word_hits(word, text, &letters, &mut read);
            seen.extend(hits.into_iter().map(|hit| (word.nth, hit)));
        }
        seen
    }

    /// The byte spans of `text` (`letters` as the plain pass reads it) where
    /// `word` stands, none inside a longer permitted name as it is written.
    fn word_hits(
        &self,
        word: &Word<'_>,
        text: &str,
        letters: &[Letter],
        read: &mut HashMap<char, char>,
    ) -> Vec<(usize, usize)> {
        let mut hits = letter_hits(text, letters, &word.letters, &[]);
        if hits.is_empty() {
            return hits;
        }
        let keep: Vec<(usize, usize)> = self
            .permitted
            .iter()
            .map(|p| (p, letters_of(p, read)))
            .filter(|(_, long)| long.len() > word.letters.len())
            .flat_map(|(p, long)| {
                let mut hits = letter_hits(text, letters, &long, &[]);
                hits.retain(|(a, z)| written_as(p, &text[*a..*z]));
                hits
            })
            .collect();
        if !keep.is_empty() {
            hits = letter_hits(text, letters, &word.letters, &keep);
        }
        hits.retain(|(a, z)| may_be(word.name, &text[*a..*z]));
        hits
    }
}

/// A card's value that is sent, never drawn (an action's `data`, an
/// Input.ChoiceSet's or Input.Toggle's values): left as the bot sent it,
/// so what the card sends back is what the bot gave, not a masked copy
/// (and a toggle's value still matches its valueOn: Codex)
/// that two hidden people could share (Codex). (A choice's `value`:
/// scrub_choices.)
fn card_operational(card_type: &str, k: &str) -> bool {
    let t = card_type.to_ascii_lowercase();
    (t.starts_with("action.") && k == "data")
        || (t == "input.choiceset" && k == "value")
        || (t == "input.toggle" && (k == "value" || k == "valueOn" || k == "valueOff"))
}

/// A card's choices (`[{title, value}]`) with `f` applied to each but its
/// `value`, which is sent, not drawn (card_operational).
fn scrub_choices(choices: &mut Value, mut f: impl FnMut(&mut Value)) {
    let Value::Array(list) = choices else {
        f(choices);
        return;
    };
    for c in list {
        match c {
            Value::Object(map) => {
                for (k, e) in map.iter_mut() {
                    if k != "value" {
                        f(e);
                    }
                }
            }
            other => f(other),
        }
    }
}

/// A key whose value is an address or an identity, not text to read (a
/// file's URL, a link, a path): left as it is.
fn operational_key(k: &str) -> bool {
    let k = k.to_ascii_lowercase();
    ["url", "link", "href", "src", "path", "uri"]
        .iter()
        .any(|w| k.contains(w))
        || id_key(&k)
}

/// A value that is an address rather than text: a path, or a scheme with
/// what an address has after it. The scheme is read without case, as a
/// link's is (html_safe::link_ok: "HTTPS://..." opens too, Codex); text
/// that only looks like one ("Data:Ann", "Https:Ann") is text.
fn operational_value(s: &str) -> bool {
    if s.starts_with('/') {
        return true;
    }
    let Some((scheme, rest)) = s.split_once(':') else {
        return false;
    };
    let is = |name: &str| scheme.eq_ignore_ascii_case(name);
    if is("http") || is("https") {
        rest.starts_with("//")
    } else if is("file") {
        rest.starts_with('/')
    } else if is("msteams") {
        rest.starts_with(['/', '?'])
    } else if is("data") {
        // Its media type, then a comma.
        rest.split_once(',')
            .is_some_and(|(kind, _)| kind.contains('/'))
    } else {
        is("mailto") && !rest.is_empty()
    }
}

/// Tags drawn as a break between words: a line break, a rule, and every
/// block-level element of Qt's rich text (its HTML subset: address,
/// blockquote, center, dd/dl/dt, div, h1-h6, hr, li/ol/ul, p, pre, table
/// and its parts) (Codex).
const BREAKS: [&str; 28] = [
    "br",
    "hr",
    "p",
    "div",
    "pre",
    "blockquote",
    "address",
    "center",
    "li",
    "ul",
    "ol",
    "dl",
    "dt",
    "dd",
    "table",
    "thead",
    "tbody",
    "tfoot",
    "tr",
    "td",
    "th",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "caption",
];

/// `s` as names are compared (TASK-0642): in its compatibility
/// decomposition (NFKD: a fullwidth "Ａ", a ligature "ﬁ" and other
/// compatibility forms as their plain letters, accents as combining marks),
/// case-folded (each character's whole lower case, a final "ς" as "σ", "ß"
/// as "ss"), and decomposed again, so "José" written with "é" or with "e"
/// and a combining accent, "Ａｎｎ" and "ANN" are all "ann" (Codex
/// security review; the coordinator's NFKC check).
pub(crate) fn fold(s: &str) -> String {
    // (ASCII is its own canonical form, with nothing drawn as nothing in
    // it: its lower case.)
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let nfkd = icu_normalizer::DecomposingNormalizerBorrowed::new_nfkd();
    // (What is drawn as nothing isn't part of it: invisible.)
    let folded: String = nfkd
        .normalize(s)
        .chars()
        .filter(|c| !invisible(*c))
        .flat_map(case_fold)
        .collect();
    nfkd.normalize(&folded).into_owned()
}

/// Whether `c` (as fold writes it) is a mark that a name is read without
/// (TASK-0928): one that people leave out, or take another for, when they
/// type a name. An accent, a letter's stroke ("Ø" looks like "O" and one:
/// look_alike), an Arabic or Hebrew vowel point, a Hindi letter's dot.
///
/// Not a mark that makes another letter and is always written: the voicing
/// of a Japanese kana ("が" isn't "か"; combining class 8), the sign that
/// takes an Indic letter's vowel away (9), a Telugu vowel's second half (84,
/// 91), and none of the scripts written without spaces (a Thai vowel or
/// tone), where no edge keeps a name out of other words ([`joins`]). Nor
/// the small signs above Quranic text, which stand for a letter's own dots
/// in look_alike ("ش" is "س" and three dots, another letter).
fn left_out_mark(c: char) -> bool {
    if c.is_ascii() {
        return false;
    }
    let class = icu_normalizer::properties::CanonicalCombiningClassMapBorrowed::new().get_u8(c);
    !matches!(class, 0 | 8 | 9 | 84 | 91)
        && !matches!(c, '\u{610}'..='\u{617}' | '\u{6d6}'..='\u{6ed}')
        && !unspaced(c)
}

/// `s` (as fold writes it) without the marks a name is read without.
fn without_marks(s: &str) -> String {
    s.chars().filter(|c| !left_out_mark(*c)).collect()
}

/// `s` as a name in text is matched (TASK-0903): folded (fold), with each
/// letter from another script that looks like another letter as the one it
/// looks like (its Unicode TR39 confusable skeleton: a Cyrillic "а" as "a"),
/// folded again, and without its accents ("Zoë" is "zoe", "Søren" "soren":
/// left_out_mark, TASK-0928). ASCII is left as it is: a digit for a letter
/// ("4nn") is out of scope (it would match ordinary text).
pub(crate) fn looks(s: &str) -> String {
    let folded = without_marks(&fold(s));
    if folded.is_ascii() {
        return folded;
    }
    let alike: String = folded.chars().flat_map(look_alike).collect();
    without_marks(&fold(&alike))
}

/// How many characters `s` is as it is matched (looks): of two names, the
/// longer one, however their accents are written.
fn read_len(s: &str) -> usize {
    if s.is_ascii() {
        return s.len();
    }
    looks(s).chars().count()
}

/// Whether `shown`, found where `name` was looked for, may be that name: a
/// name of one letter with an accent ("É", "Ø") is taken only as it is
/// written, as without it it is any "e" or "o" of a text (TASK-0928).
fn may_be(name: &str, shown: &str) -> bool {
    read_len(name) > 1
        || !fold(name).chars().flat_map(look_alike).any(left_out_mark)
        || fold(name) == fold(shown)
}

/// Whether `shown`, a stretch of text, is the permitted name `name` (as fold
/// writes it) as it is written: but for case and its canonical form the same,
/// accents and look-alike letters too. Only there does a hidden name inside
/// it stay: "Zoë Lee Smith" may be a hidden "Zoë Lee" with a word after her,
/// not the "Zoe Lee Smith" on show (TASK-0928, Codex security review).
fn written_as(name: &str, shown: &str) -> bool {
    fold(shown) == name
}

/// `s` as a name in text is matched, case kept until each look-alike
/// letter is read (TASK-0903, Codex): a Greek capital "Ν" looks like "N",
/// its lower case "ν" like "v". (looks reads them in lower case: a
/// Cyrillic "І" is an "l" as written, an "i" in lower case. Text is
/// matched both ways.)
pub(crate) fn looks_cased(s: &str) -> String {
    if s.is_ascii() {
        return fold(s);
    }
    let nfkd = icu_normalizer::DecomposingNormalizerBorrowed::new_nfkd();
    let shown: String = nfkd
        .normalize(s)
        .chars()
        .filter(|c| !invisible(*c) && !left_out_mark(*c))
        .collect();
    let alike: String = shown.chars().flat_map(look_alike).collect();
    without_marks(&fold(&alike))
}

/// Whether `a` and `b` read as the same name (looks, or looks_cased).
fn looks_alike(a: &str, b: &str) -> bool {
    looks(a) == looks(b) || looks_cased(a) == looks_cased(b)
}

/// `c` as the characters it looks like (its TR39 skeleton), when it's
/// outside ASCII; else itself. An "ð" is a "d" with a stroke, as its capital
/// is there (the table has the sign "∂" for it): a name of that one letter
/// needs its stroke ([`may_be`], Codex).
///
/// A letter there with an accent stays itself where accents aren't left out
/// of names (TASK-0928): it would be read without what makes it that letter
/// (a Hindi "ं" is a dot there, a Telugu "భ" a "బ" with one).
fn look_alike(c: char) -> Vec<char> {
    if c.is_ascii() {
        return vec![c];
    }
    if c == 'ð' {
        return vec!['d', '\u{335}'];
    }
    let mut buf = [0u8; 4];
    let alike: Vec<char> =
        unicode_security::confusable_detection::skeleton(c.encode_utf8(&mut buf)).collect();
    let kept =
        alike.iter().any(|m| left_out_mark(*m)) && !alike.first().is_some_and(|l| has_accents(*l));
    if kept { vec![c] } else { alike }
}

/// Whether `c` is a letter of a script whose accents people leave out of
/// names, or a sign of none (an empty set's "∅" for an "Ø").
fn has_accents(c: char) -> bool {
    use icu_properties::props::Script;
    matches!(
        icu_properties::CodePointMapData::<Script>::new().get(c),
        Script::Latin
            | Script::Greek
            | Script::Cyrillic
            | Script::Arabic
            | Script::Hebrew
            | Script::Common
    )
}

/// Whether `c` (outside ASCII) looks like something else: text with one
/// is matched as it looks (across_html).
fn looks_like_another(c: char) -> bool {
    !c.is_ascii() && look_alike(c) != [c]
}

/// The separators a name's letters can be spaced out with ("A.n.n").
const LETTER_SEPARATORS: [char; 12] = [' ', '.', '-', '_', '*', '·', '•', '/', '|', '+', '~', ','];

/// Text with its spaced-out letters closed up (close_spaced_letters): each
/// character kept, its owner, where it stood in the text, and how long the
/// text was.
struct Closed {
    text: Vec<char>,
    owner: Vec<(usize, usize)>,
    kept: Vec<usize>,
    total: usize,
}

/// `text` (each character with its `owner`) with its spaced-out letters
/// closed up (TASK-0903): three or more single letters or digits (each with
/// the marks drawn on it: "é" is "e" and an accent here; Codex), each
/// after the first following the same separator ("A.n.n", "A n n",
/// "R.é.m.y"), lose the separators between them (and one right after the
/// last). Mixed or doubled separators aren't closed up.
fn close_spaced_letters(text: &[char], owner: &[(usize, usize)]) -> Closed {
    // Where a letter and the marks drawn on it end.
    let unit_end = |k: usize| {
        let mut e = k + 1;
        while text.get(e).is_some_and(|c| mark(*c)) {
            e += 1;
        }
        e
    };
    // A letter standing alone: no letter (or mark) right before it, none
    // after its marks.
    let single = |k: usize| {
        text.get(k)
            .is_some_and(|c| c.is_alphanumeric() && !mark(*c))
            && (k == 0 || !(text[k - 1].is_alphanumeric() || mark(text[k - 1])))
            && text.get(unit_end(k)).is_none_or(|c| !c.is_alphanumeric())
    };
    let mut drop = vec![false; text.len()];
    let mut i = 0;
    while i < text.len() {
        if !single(i) {
            i += 1;
            continue;
        }
        let mut end = unit_end(i);
        let Some(&sep) = text.get(end).filter(|c| LETTER_SEPARATORS.contains(c)) else {
            i = end;
            continue;
        };
        let mut seps = Vec::new();
        while text.get(end) == Some(&sep) && single(end + 1) {
            seps.push(end);
            end = unit_end(end + 1);
        }
        if seps.len() >= 2 {
            for k in seps {
                drop[k] = true;
            }
            // (A separator right after the last letter: "A.n.n.")
            if text.get(end) == Some(&sep) && text.get(end + 1).is_none_or(|c| !c.is_alphanumeric())
            {
                drop[end] = sep != ' ';
            }
        }
        i = end.max(i + 1);
    }
    let kept: Vec<usize> = (0..text.len()).filter(|k| !drop[*k]).collect();
    Closed {
        text: kept.iter().map(|k| text[*k]).collect(),
        owner: kept.iter().map(|k| owner[*k]).collect(),
        kept,
        total: text.len(),
    }
}

/// Whether `s` has letters spaced out (close_spaced_letters closes some up).
fn spaced_letters(s: &str) -> bool {
    let text: Vec<char> = s.chars().collect();
    let owner: Vec<(usize, usize)> = (0..text.len()).map(|k| (k, k + 1)).collect();
    close_spaced_letters(&text, &owner).text.len() != text.len()
}

/// `c` case-folded: its whole lower case, a final sigma as any other, and
/// a sharp s as "ss" (its full case folding).
fn case_fold(c: char) -> Vec<char> {
    if matches!(c, 'ß' | 'ẞ') {
        return vec!['s', 's'];
    }
    lower(c).collect()
}

/// `c`'s whole lower case, a final sigma as any other.
fn lower(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase().map(|l| if l == 'ς' { 'σ' } else { l })
}

/// Whether `s` is already in the form fold compares in (NFKD, with no
/// sharp s, whose folding is two letters): the plain pass can match it.
fn decomposed(s: &str) -> bool {
    s.is_ascii()
        || (icu_normalizer::DecomposingNormalizerBorrowed::new_nfkd().is_normalized(s)
            && !s.contains(['ß', 'ẞ']))
}

/// Whether `c` is drawn on the character before it (a combining mark: its
/// canonical decomposition starts with one).
fn mark(c: char) -> bool {
    // (No ASCII character is a mark.)
    if c.is_ascii() {
        return false;
    }
    let nfd = icu_normalizer::DecomposingNormalizerBorrowed::new_nfd();
    let mut buf = [0u8; 4];
    nfd.normalize(c.encode_utf8(&mut buf))
        .chars()
        .next()
        .is_some_and(|d| {
            icu_normalizer::properties::CanonicalCombiningClassMapBorrowed::new().get_u8(d) != 0
        })
}

/// Whether `c` is an explicit bidi control or mark (an embedding, override
/// or isolate, LRM, RLM, ALM): what makes text drawn in another order than
/// it is stored.
fn bidi_control(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}' | '\u{61c}')
}

/// `html` without the text colours and backgrounds its tags' style
/// attributes set (`color`, `background-color`, `background`; an attribute
/// left with nothing goes), or None when they set none: drawn in the view's
/// own colours, on its own surface. Text between tags stays as it is.
fn without_colors(html: &str) -> Option<String> {
    if !html.contains("style=") && !html.contains("STYLE=") && !html.contains("Style=") {
        return None;
    }
    let mut out = String::with_capacity(html.len());
    let mut changed = false;
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>').map(|c| open + c) else {
            break;
        };
        out.push_str(&rest[..open]);
        let tag = &rest[open..close];
        match tag.to_ascii_lowercase().find(" style=\"") {
            Some(at) => {
                let start = at + " style=\"".len();
                let len = tag[start..].find('"').unwrap_or(tag.len() - start);
                let kept: Vec<&str> = tag[start..start + len]
                    .split(';')
                    .map(str::trim)
                    .filter(|d| {
                        let key = d.split(':').next().unwrap_or_default().trim();
                        let colour = ["color", "background-color", "background"]
                            .iter()
                            .any(|k| key.eq_ignore_ascii_case(k));
                        changed |= colour;
                        !colour && !d.is_empty()
                    })
                    .collect();
                out.push_str(&tag[..at]);
                if !kept.is_empty() {
                    out.push_str(" style=\"");
                    out.push_str(&kept.join("; "));
                    out.push('"');
                }
                out.push_str(tag.get(start + len + 1..).unwrap_or_default());
            }
            None => out.push_str(tag),
        }
        rest = &rest[close..];
    }
    out.push_str(rest);
    changed.then_some(out)
}

/// `s` without its explicit bidi controls and marks (the characters and
/// their character references), or None when it has none.
fn without_bidi(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    let mut changed = false;
    let mut i = 0;
    while let Some(c) = s[i..].chars().next() {
        if c == '&'
            && let Some((d, len)) = teams_cli::html_safe::char_ref_at(&s[i..])
            && !d.is_empty()
            && d.chars().all(bidi_control)
        {
            changed = true;
            i += len;
            continue;
        }
        if bidi_control(c) {
            changed = true;
        } else {
            out.push(c);
        }
        i += c.len_utf8();
    }
    changed.then_some(out)
}

/// A character the view draws as nothing (a soft hyphen, a zero-width
/// space or joiner, a word joiner, a byte-order mark, an invisible
/// separator...): left out of the text names are looked for in, and of the
/// names (fold), so one inside a name doesn't hide it.
fn invisible(c: char) -> bool {
    // Every Default_Ignorable_Code_Point (Unicode's: U+2063 INVISIBLE
    // SEPARATOR, bidi controls, variation selectors, tags...), not a list
    // of the ones found so far (Codex security review), and every control
    // character that isn't white space (NUL and the like: drawn as
    // nothing, or a sender's way to split a name).
    (c.is_control() && !c.is_whitespace())
        || icu_properties::CodePointSetData::new::<icu_properties::props::DefaultIgnorableCodePoint>()
            .contains(c)
}

/// Whether `c` joins the letters beside it into one word: a letter or a
/// digit, and "_", "@", "/" and "\\" (an address or a file name). A letter
/// of a script written without spaces between its words (Chinese,
/// Japanese, Korean with its particles, Thai and its neighbours) doesn't:
/// a name written right beside one is a word of its own there.
///
/// A name of one such letter ("明") keeps the edge any letter makes
/// (`lone`): written beside another of them it is a word's part ("明天"),
/// not the name.
///
/// A name with a space in it (`spaced`) can't be part of an address, so
/// "_", "@", "/" and "\\" (and a "." with more after it) are its edge like
/// any punctuation: "notes_Ann Lee_old", "Ann Lee.pdf" (an address in a
/// link stays: address_values, operational_value). A name of one word can
/// be: "@" and "/" are its edge where they stand in no address ([`Edges`]).
fn joins(c: char, lone: bool, spaced: bool) -> bool {
    if matches!(c, '_' | '@' | '/' | '\\') {
        return !spaced;
    }
    c.is_alphanumeric() && (lone || !unspaced(c))
}

/// The edges of words in a text, read by its characters (`at`).
struct Edges<F> {
    at: F,
    /// The run of characters last looked at and whether it is an address: a
    /// text can hold thousands of names in one.
    run: std::cell::Cell<(usize, usize, bool)>,
    /// The text between white space last looked at and where in it a scheme
    /// begins.
    token: std::cell::Cell<(usize, usize, Option<usize>)>,
}

impl<F: Fn(usize) -> Option<char>> Edges<F> {
    fn new(at: F) -> Self {
        Self {
            at,
            run: (0, 0, false).into(),
            token: (0, 0, None).into(),
        }
    }

    /// Whether a name ends (`step` 1) or begins (-1) beside the character at
    /// `k`: not in an address or a file name ("_", "@", "/" and "\\" join,
    /// and so does a "." with more of the word beyond it: "ann.lee",
    /// "ann_contoso_com", "ann@contoso"; Codex), nor beside a letter,
    /// [`joins`]. A name of one word also ends at a slash and begins after a
    /// slash or an "@" that are in no address: "Ann/Bob", "/Ann", "@Ann"
    /// (TASK-1411).
    fn edge(&self, k: Option<usize>, step: isize, lone: bool, spaced: bool) -> bool {
        let Some((k, c)) = k.and_then(|k| Some((k, (self.at)(k)?))) else {
            return true;
        };
        let beyond = k.checked_add_signed(step).and_then(&self.at);
        match c {
            '.' if !spaced => beyond.is_none_or(|d| !joins(d, lone, spaced)),
            '/' if !spaced => !self.address_at(k),
            '@' if !spaced && step < 0 => {
                beyond.is_none_or(|d| {
                    !d.is_alphanumeric() && !mark(d) && !matches!(d, '.' | '_' | '-' | '+')
                }) && !self.address_at(k)
            }
            _ => !joins(c, lone, spaced),
        }
    }

    /// Whether the character at `k` is in an address: after a scheme with no
    /// white space between, or in a run that is one ([`address`]).
    fn address_at(&self, k: usize) -> bool {
        let (from, to, scheme) = self.token.get();
        let scheme = if (from..to).contains(&k) {
            scheme
        } else {
            let (from, token) = self.around(k, |c| !c.is_whitespace());
            let scheme = scheme_at(&token).map(|s| from + s);
            self.token.set((from, from + token.len(), scheme));
            scheme
        };
        if scheme.is_some_and(|s| s <= k) {
            return true;
        }
        let (from, to, known) = self.run.get();
        if (from..to).contains(&k) {
            return known;
        }
        let (from, run) = self.around(k, |c| {
            c.is_alphanumeric() || mark(c) || "-._~:/\\?#&=%+@$".contains(c)
        });
        let is = address(&run);
        self.run.set((from, from + run.len(), is));
        is
    }

    /// The characters around `k` that are `part` of the same piece of text,
    /// and where they begin.
    fn around(&self, k: usize, part: impl Fn(char) -> bool) -> (usize, Vec<char>) {
        let read = |k: usize| (self.at)(k).filter(|c| part(*c));
        let mut from = k;
        while from > 0 && read(from - 1).is_some() {
            from -= 1;
        }
        (from, (from..).map_while(read).collect())
    }
}

/// Whether `run`, characters with no space or other punctuation between
/// them, is a link, a mail address, a file's name or a path rather than
/// words with a slash or an "@": "x.example/Ann", "https://x/Ann",
/// "ann@contoso.com", "C:\\Ann", "/home/ann", not "Ann/Bob", "/Ann" or
/// "@Ann".
fn address(run: &[char]) -> bool {
    let word = |k: Option<usize>| {
        k.and_then(|k| run.get(k))
            .is_some_and(|c| c.is_alphanumeric())
    };
    let path = matches!(run, ['/', ..]);
    matches!(run, ['~', '/', ..])
        || run.iter().enumerate().any(|(k, c)| {
            let (before, after) = (word(k.checked_sub(1)), word(Some(k + 1)));
            match c {
                '\\' => true,
                '.' if before => after,
                '.' | ':' => run.get(k + 1) == Some(&'/'),
                '@' => before && after,
                '/' => path && k > 0 && after,
                '?' => path && after,
                _ => false,
            }
        })
}

/// Whether the text right before a name (`before`, back to its last white
/// space) is in an address: it holds a scheme ([`scheme_at`]). There a name
/// with a space keeps the address's edges ("https://x/Ann Lee.png").
fn in_address(before: impl DoubleEndedIterator<Item = char>) -> bool {
    let mut token: Vec<char> = before.rev().take_while(|c| !c.is_whitespace()).collect();
    token.reverse();
    scheme_at(&token).is_some()
}

/// Where in `token` (text with no white space) an address begins: at a
/// scheme ("https://", "mailto:"...) that begins it or follows something
/// other than a letter.
fn scheme_at(token: &[char]) -> Option<usize> {
    const SCHEMES: [&str; 6] = [
        "http://", "https://", "file://", "mailto:", "msteams:", "data:",
    ];
    (0..token.len()).find(|at| {
        (*at == 0 || !token[at - 1].is_alphanumeric())
            && SCHEMES.iter().any(|s| {
                token.len() - at >= s.len()
                    && s.chars()
                        .zip(&token[*at..])
                        .all(|(s, c)| s == c.to_ascii_lowercase())
            })
    })
}

/// Whether `word` (a name, as matched) is one letter of a script written
/// without spaces: its edges are any letter's (joins).
fn lone_unspaced(word: &[char]) -> bool {
    matches!(word, [c] if unspaced(*c))
}

/// Whether `c` is a letter of a script written without spaces between its
/// words (joins).
fn unspaced(c: char) -> bool {
    use icu_properties::props::Script;
    !c.is_ascii()
        && matches!(
            icu_properties::CodePointMapData::<Script>::new().get(c),
            Script::Han
                | Script::Hiragana
                | Script::Katakana
                | Script::Hangul
                | Script::Bopomofo
                | Script::Yi
                | Script::Thai
                | Script::Lao
                | Script::Khmer
                | Script::Myanmar
                | Script::Tibetan
        )
}

/// `html` with each of `names` that its shown text holds (tags left out,
/// entities read, as a whole word, ignoring case) replaced by `with`,
/// across tags and entities: the first piece of text the name covers
/// takes `with`, the rest of the name's text goes, and the tags stay.
/// A name inside a longer permitted one stays where that is written as it is
/// ([`written_as`]). Without `tags` (a body with no markup), a "<" is text
/// like any other. `seen`: where the text as it is written holds one too.
fn across_html(
    html: &str,
    names: &[String],
    permitted: &[String],
    with: &str,
    tags: bool,
    seen: &[Seen],
) -> String {
    // The shown text: each character with the source bytes it comes from.
    let mut shown: Vec<(char, usize, usize)> = Vec::new();
    // White space as it is drawn: any run of it (spaces, line ends, no-break
    // spaces, breaks) is one space.
    fn push(shown: &mut Vec<(char, usize, usize)>, c: char, s0: usize, s1: usize) {
        if c.is_whitespace() {
            if shown.last().is_none_or(|l| l.0 != ' ') {
                shown.push((' ', s0, s1));
            }
        } else {
            shown.push((c, s0, s1));
        }
    }
    let b = html.as_bytes();
    let mut i = 0;
    // (Text colours and backgrounds are gone by now, without_colors: text
    // is drawn in the view's colours, so none of it is drawn unseen.)
    while i < html.len() {
        if tags && b[i] == b'<' {
            let end = html[i..].find('>').map_or(html.len(), |e| i + e + 1);
            // A line break or a block's edge is drawn as a break: read as a
            // space, so a name split by one is still found (Codex).
            let name: String = html[i + 1..]
                .trim_start_matches('/')
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect::<String>()
                .to_ascii_lowercase();
            if BREAKS.contains(&name.as_str()) {
                push(&mut shown, ' ', i, i);
            }
            i = end;
            continue;
        }
        // Every character reference as the view reads it, numeric and
        // named (`A&#110;n`, `L&eacute;e`; Codex).
        if b[i] == b'&'
            && let Some((decoded, len)) = teams_cli::html_safe::char_ref_at(&html[i..])
        {
            let mut at = i;
            for c in decoded.chars() {
                // (A two-character reference: the second takes no bytes.)
                let end = if at == i { i + len } else { at };
                if !invisible(c) {
                    push(&mut shown, c, at, end);
                }
                at = end;
            }
            i += len;
            continue;
        }
        let c = html[i..].chars().next().unwrap_or(' ');
        let len = c.len_utf8();
        if !invisible(c) {
            push(&mut shown, c, i, i + len);
        }
        i += len;
    }
    // The shown text in pieces a canonical form can reorder within: a
    // character and the marks drawn on it (each a span of `shown`).
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    for (i, (c, _, _)) in shown.iter().enumerate() {
        match pieces.last_mut() {
            Some(p) if mark(*c) => p.1 = i + 1,
            _ => pieces.push((i, i + 1)),
        }
    }
    // The shown text folded as the names are (fold: one canonical form, each
    // character's whole lower case: "İ" is "i̇", two characters; Codex),
    // each folded character with the span of `shown` it comes from: its
    // own character, or its whole piece when the canonical form reorders
    // the marks of two (Codex security review). Once as each look-alike
    // letter looks in lower case (looks), once as it looks as written
    // (looks_cased: a Greek capital "Ν" is an "N", its lower case "ν" a
    // "v"; Codex), TASK-0903.
    // Each character's two readings, read once (text repeats its letters;
    // timed: TASK-0903): as it looks in lower case (looks) and as written
    // (looks_cased).
    let ascii = shown.iter().all(|(c, _, _)| c.is_ascii());
    let mut memo: HashMap<char, (String, String)> = HashMap::new();
    let readings: Vec<(String, String)> = shown
        .iter()
        .map(|(c, _, _)| {
            memo.entry(*c)
                .or_insert_with(|| {
                    let s = c.to_string();
                    if ascii {
                        let l = s.to_ascii_lowercase();
                        (l.clone(), l)
                    } else {
                        (looks(&s), looks_cased(&s))
                    }
                })
                .clone()
        })
        .collect();
    // Whether some character reads differently in length the two ways, or
    // some piece is a letter with marks (read whole): then the text is also
    // read the second way as a whole.
    let uneven = !ascii
        && (readings
            .iter()
            .any(|(a, b)| a.chars().count() != b.chars().count())
            || pieces.iter().any(|(a, z)| z - a > 1));
    // Each character also keeps the other reading where it differs and is
    // as long (`alt`): a name with one look-alike of each kind ("Νick Іvan")
    // matches letter by letter (Codex).
    let folded_by = |cased: bool| {
        let f: fn(&str) -> String = if cased { looks_cased } else { looks };
        let mut text: Vec<char> = Vec::new();
        let mut owner: Vec<(usize, usize)> = Vec::new();
        let mut alt: Vec<Option<char>> = Vec::new();
        for &(a, z) in &pieces {
            let pick = |k: usize| {
                let (l, c) = &readings[k];
                if cased { (c, l) } else { (l, c) }
            };
            let whole =
                (z - a > 1).then(|| f(&shown[a..z].iter().map(|s| s.0).collect::<String>()));
            let each_concat: String = (a..z).map(|k| pick(k).0.as_str()).collect();
            if whole.as_ref().is_none_or(|w| *w == each_concat) {
                for k in a..z {
                    let (mine, theirs) = pick(k);
                    // (A mark it is read without: with its letter below. No
                    // search from each one, a text can hold thousands in a
                    // row; Codex.)
                    if mine.is_empty() {
                        continue;
                    }
                    // (With the marks after it that it is read without: they
                    // go with it; TASK-0928.)
                    let end = (k + 1..z).find(|m| !pick(*m).0.is_empty()).unwrap_or(z);
                    let mine: Vec<char> = mine.chars().collect();
                    let theirs: Vec<char> = theirs.chars().collect();
                    for (n, l) in mine.iter().enumerate() {
                        text.push(*l);
                        owner.push((k, end));
                        alt.push(
                            (theirs.len() == mine.len() && theirs[n] != *l).then(|| theirs[n]),
                        );
                    }
                }
            } else {
                for l in whole.unwrap_or_default().chars() {
                    text.push(l);
                    owner.push((a, z));
                    alt.push(None);
                }
            }
        }
        // The same text with its spaced-out letters closed up ("A.n.n L.e.e"
        // is "Ann Lee", "A n n" "Ann": close_spaced_letters), and where each
        // character kept stood.
        let closed = close_spaced_letters(&text, &owner);
        let closed_alt: Vec<Option<char>> = closed.kept.iter().map(|k| alt[*k]).collect();
        (f, text, owner, alt, closed, closed_alt)
    };
    // (Text all in ASCII reads the same both ways: one folding, which a name
    // is looked for in by both its readings.)
    let foldings = if uneven {
        vec![folded_by(false), folded_by(true)]
    } else {
        vec![folded_by(false)]
    };
    // Matches as spans of `shown`, starting and ending on an owner's edge:
    // in the text as shown, then in it closed up (where a name's words may
    // have run together: "A n n L e e" is "AnnLee"), there only a match
    // that takes in a separator closed up (Codex).
    // (A tag is an edge too beside a name with a space, as "Nick" alone is
    // `seen` in "x<b>Nick</b> Moss". One word split by tags has the edges the
    // text shows: it may be part of an address or of another word; Codex.)
    let tag_after = |a: (usize, usize), b: (usize, usize)| {
        tags && html[shown[a.1 - 1].2..shown[b.0].1].contains('<')
    };
    let find = |word: &str| -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (f, text, owner, alt, closed, closed_alt) in &foldings {
            // (ASCII text has the one folding: the name is looked for in it
            // by both its readings.)
            let mut readings = vec![f(word)];
            if foldings.len() == 1 {
                let cased = looks_cased(word);
                if cased != readings[0] {
                    readings.push(cased);
                }
            }
            for reading in readings {
                let w: Vec<char> = reading.chars().collect();
                let joined: Vec<char> = w.iter().copied().filter(|c| !c.is_whitespace()).collect();
                // (A name with a space: no address holds it, joins.)
                let spaced = joined.len() < w.len();
                let views = [
                    (text, owner, alt, &w, None),
                    (
                        &closed.text,
                        &closed.owner,
                        closed_alt,
                        &w,
                        Some(&closed.kept),
                    ),
                    (
                        &closed.text,
                        &closed.owner,
                        closed_alt,
                        &joined,
                        Some(&closed.kept),
                    ),
                ];
                for (text, owner, alt, w, kept) in views {
                    if w.is_empty()
                        || w.len() > text.len()
                        || (kept.is_some() && closed.kept.len() == closed.total)
                    {
                        continue;
                    }
                    // (A name of one letter of a script written without
                    // spaces: any letter is its edge, joins.)
                    let lone = lone_unspaced(w);
                    let edges = Edges::new(|k| text.get(k).copied());
                    for at in 0..=text.len() - w.len() {
                        let last = at + w.len() - 1;
                        if (0..w.len()).all(|n| text[at + n] == w[n] || alt[at + n] == Some(w[n]))
                            && (at == 0 || owner[at - 1] != owner[at])
                            && (last + 1 == text.len() || owner[last + 1] != owner[last])
                            && {
                                // (In an address a name keeps the
                                // address's edges.)
                                let spaced = spaced && !in_address(text[..at].iter().copied());
                                (edges.edge(at.checked_sub(1), -1, lone, spaced)
                                    || spaced && tag_after(owner[at - 1], owner[at]))
                                    && (edges.edge(Some(last + 1), 1, lone, spaced)
                                        || spaced && tag_after(owner[last], owner[last + 1]))
                            }
                            && kept.is_none_or(|k| k[last] - k[at] > last - at)
                        {
                            out.push((owner[at].0, owner[last].1));
                        }
                    }
                }
            }
        }
        out
    };
    let written = |a: usize, z: usize| shown[a..z].iter().map(|s| s.0).collect::<String>();
    // The permitted names, how long each is and where it stands (looked for
    // only where a hidden one is: most texts hold none).
    let mut permitted_at: Option<Vec<(usize, usize, usize)>> = None;
    // Where each cut begins and ends, none in another.
    let mut cuts: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    for (nth, name) in names.iter().enumerate() {
        let mut found = find(name);
        found.retain(|(a, z)| may_be(name, &written(*a, *z)));
        found.extend(seen.iter().filter(|(n, _)| *n == nth).map(|(_, (a, z))| {
            (
                shown.partition_point(|(_, _, s1)| s1 <= a),
                shown.partition_point(|(_, s0, _)| s0 < z),
            )
        }));
        if found.is_empty() {
            continue;
        }
        let len = read_len(name);
        let keep = permitted_at.get_or_insert_with(|| {
            let mut keep = Vec::new();
            for p in permitted {
                let hits = find(p).into_iter();
                let hits = hits.filter(|(a, z)| written_as(p, &written(*a, *z)));
                keep.extend(hits.map(|(a, z)| (read_len(p), a, z)));
            }
            keep
        });
        for (a, z) in found {
            let kept = keep
                .iter()
                .any(|(long, ka, kz)| *long > len && a >= *ka && z <= *kz);
            let cut = cuts.range(..z).next_back().is_some_and(|(_, cz)| *cz > a);
            if a < z && !kept && !cut {
                cuts.insert(a, z);
            }
        }
    }
    if cuts.is_empty() {
        return html.to_string();
    }
    // In the source the name's first run of text takes `with`, its other runs
    // (between tags) go. What the shown text left out between two of its
    // characters with no tag there (a second space, a character drawn as
    // nothing) goes with the name: "Ann  Lee" leaves no space behind its
    // label.
    let with = html_escape(with);
    let mut out = String::with_capacity(html.len());
    let mut copied = 0;
    for (a, z) in cuts {
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for (_, s0, s1) in &shown[a..z] {
            match runs.last_mut() {
                Some(r) if r.1 == *s0 => r.1 = *s1,
                Some(r) if r.1 < *s0 && (!tags || !html[r.1..*s0].contains('<')) => r.1 = *s1,
                _ => runs.push((*s0, *s1)),
            }
        }
        for (k, (s0, s1)) in runs.into_iter().enumerate() {
            out.push_str(&html[copied..s0]);
            if k == 0 {
                out.push_str(&with);
            }
            copied = s1;
        }
    }
    out.push_str(&html[copied..]);
    out
}

/// The byte spans of `tag` (a tag's inside) that stay as they are written
/// when the hidden names go from it, in order and apart: each quoted value
/// that is an address (address_values), and in a real tag (its inside
/// begins with "/"? and an element name the sanitizer writes, exactly as
/// it writes it, lower case, then white space, "/" or the end) that
/// element name and each attribute name (a word directly before an "="
/// outside quotes). A "<Li>" typed in a caption, with its capital, is no
/// tag: its word goes.
fn tag_kept_spans(tag: &str) -> Vec<(usize, usize)> {
    let mut spans = address_values(tag);
    let start = usize::from(tag.starts_with('/'));
    let name_end = tag[start..]
        .find(|c: char| c.is_whitespace() || c == '/')
        .map_or(tag.len(), |e| start + e);
    let name = &tag[start..name_end];
    if !teams_cli::html_safe::RICH.tags().contains(&name) {
        return spans;
    }
    spans.push((0, name_end));
    let mut quote: Option<char> = None;
    for (i, c) in tag.char_indices().filter(|(i, _)| *i >= name_end) {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '=' => {
                let w = tag[..i]
                    .trim_end_matches(|d: char| {
                        d.is_ascii_alphanumeric() || matches!(d, '-' | '_' | ':')
                    })
                    .len();
                if w < i {
                    spans.push((w, i));
                }
            }
            None => {}
        }
    }
    spans.sort_unstable();
    spans
}

/// The byte spans of the quoted values in `tag` (a tag's inside) that
/// are addresses, quotes left out, in order.
fn address_values(tag: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut i = 0;
    while let Some(q) = tag[i..].find(['"', '\'']).map(|q| i + q) {
        let quote = &tag[q..=q];
        let Some(len) = tag[q + 1..].find(quote) else {
            break;
        };
        let value = &tag[q + 1..q + 1 + len];
        if operational_value(value) && !value.contains(char::is_whitespace) {
            spans.push((q + 1, q + 1 + len));
        }
        i = q + 2 + len;
    }
    spans
}

/// `html` with `f` applied to what lies between each "<" and its ">" (or
/// the end, when no ">" comes), the rest as it is: what html_texts leaves
/// out.
fn map_tag_text(html: &str, f: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..=lt]);
        rest = &rest[lt + 1..];
        let gt = rest.find('>').unwrap_or(rest.len());
        out.push_str(&f(&rest[..gt]));
        rest = &rest[gt..];
    }
    out.push_str(rest);
    out
}

/// The pieces of `html` that are text (not its tags and their attributes,
/// where links are), each with where it begins.
fn html_texts(html: &str) -> Vec<(usize, &str)> {
    let mut texts = Vec::new();
    let mut from = 0;
    while let Some(lt) = html[from..].find('<').map(|lt| from + lt) {
        texts.push((from, &html[from..lt]));
        let Some(gt) = html[lt..].find('>') else {
            return texts;
        };
        from = lt + gt + 1;
    }
    texts.push((from, &html[from..]));
    texts
}

/// HTML text (`s`, no tags) as it reads: its character references
/// decoded.
fn decoded(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(c) = s[i..].chars().next() {
        if c == '&'
            && let Some((d, len)) = teams_cli::html_safe::char_ref_at(&s[i..])
        {
            out.push_str(&d);
            i += len;
            continue;
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// `s` as HTML text writes it.
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// A letter of a text as the plain pass reads it, and the bytes it stands
/// for, the marks it is read without among them.
type Letter = (char, usize, usize);

/// `text` as the plain pass reads it: letter by letter ([`plain_letter`]),
/// each with the marks after it that a name is read without
/// ([`left_out_mark`]). `seen` keeps the letters read.
fn plain_letters(text: &str, seen: &mut HashMap<char, char>) -> Vec<Letter> {
    let mut letters: Vec<Letter> = Vec::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if c.is_ascii() {
            letters.push((c.to_ascii_lowercase(), at, end));
            continue;
        }
        match letters.last_mut() {
            Some(last) if left_out_mark(c) => last.2 = end,
            _ => {
                let read = *seen.entry(c).or_insert_with(|| plain_letter(c));
                letters.push((read, at, end));
            }
        }
    }
    letters
}

/// The letters of `text` alone, as the plain pass reads them.
fn letters_of(text: &str, seen: &mut HashMap<char, char>) -> Vec<char> {
    let read = plain_letters(text, seen);
    read.into_iter().map(|(c, _, _)| c).collect()
}

/// `c` as the plain pass reads it: a letter as looks reads it when that is
/// one letter ("É" is "e"), any other character in lower case. (Not a sign,
/// nor a letter of a script written without spaces: either may be a name's
/// edge, and what it looks like may not.)
fn plain_letter(c: char) -> char {
    let lower = lower(c).next().unwrap_or(c);
    if !c.is_alphabetic() || unspaced(c) {
        return lower;
    }
    let read = looks(c.encode_utf8(&mut [0u8; 4]));
    let mut read = read.chars();
    match (read.next(), read.next()) {
        (Some(l), None) if l.is_alphanumeric() => l,
        _ => lower,
    }
}

/// `text` with each of the byte spans `hits` (in order and apart) replaced
/// by `with`.
fn replaced(text: &str, hits: &[(usize, usize)], with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (a, z) in hits {
        out.push_str(&text[copied..*a]);
        out.push_str(with);
        copied = *z;
    }
    out.push_str(&text[copied..]);
    out
}

/// The byte spans of `text` (`t` as the plain pass reads it) where the name
/// `w` stands as a whole word, ignoring case and accents, none inside one of
/// the `keep` byte spans, in order and apart.
fn letter_hits(
    text: &str,
    t: &[Letter],
    w: &[char],
    keep: &[(usize, usize)],
) -> Vec<(usize, usize)> {
    if w.is_empty() || t.len() < w.len() {
        return Vec::new();
    }
    // A word ends at a space or punctuation, not inside an address or a
    // file name; nor does a letter of a script written without spaces,
    // beside a name that isn't one such letter ([`Edges`]).
    let lone = lone_unspaced(w);
    let spaced = w.iter().any(|c| c.is_whitespace());
    let edges = Edges::new(|k| t.get(k).map(|(c, _, _)| *c));
    let mut hits = Vec::new();
    let mut i = 0;
    while i + w.len() <= t.len() {
        let (_, start, _) = t[i];
        let (_, _, end) = t[i + w.len() - 1];
        let hit = t[i..i + w.len()].iter().zip(w).all(|((c, _, _), d)| c == d)
            && !keep.iter().any(|(a, b)| *a <= start && end <= *b)
            && {
                // (In an address a name keeps the address's edges.)
                let spaced = spaced && !in_address(text[..start].chars());
                edges.edge(i.checked_sub(1), -1, lone, spaced)
                    && edges.edge(Some(i + w.len()), 1, lone, spaced)
            };
        if hit {
            hits.push((start, end));
            i += w.len();
        } else {
            i += 1;
        }
    }
    hits
}

/// How many meetings' masks one chat thread keeps by their post (a
/// channel's meetings) before the oldest are folded into the one kept for
/// the thread as a whole, which nothing but a sign-out takes away: a
/// channel with a weekly hidden-name meeting doesn't grow the file without
/// end, and its newest meetings stay apart.
const KEPT_POSTS_PER_THREAD: usize = 32;

/// A meeting post id (a channel meeting's message id); "0" and "" name none.
fn real_post(post: &str) -> bool {
    !post.is_empty() && post != "0"
}

/// Where the masking for a meeting in `thread` with post `post` is kept:
/// the thread and the post when the post is known, else the thread.
pub(crate) fn meeting_key(thread: &str, post: &str) -> String {
    let t = thread.to_ascii_lowercase();
    if real_post(post) {
        format!("{t}#{post}")
    } else {
        t
    }
}

/// A team channel's thread: its meetings share it, each by its post.
fn is_channel(thread: &str) -> bool {
    let t = thread.to_ascii_lowercase();
    t.ends_with("@thread.tacv2") || t.ends_with("@thread.skype")
}

/// The thread a kept mask's key is for.
fn key_thread(key: &str) -> &str {
    key.split('#').next().unwrap_or(key)
}

/// A kept key's post as a number (message ids are times: a larger one is
/// newer); the thread's own key is the oldest.
fn key_post_order(key: &str) -> u64 {
    key.split_once('#')
        .and_then(|(_, p)| p.parse().ok())
        .unwrap_or(0)
}

/// Two meetings' masks for one chat, as strict as either: anyone either
/// hides is hidden, a name either takes out of the text is taken out, a
/// name is shown as it is only when both show it. (Too much masking is the
/// safe side.) Someone hidden in one whose real name the other gave you
/// (`revealed`): that name is taken out of the text too, and isn't one
/// shown as it is, as [`learned`] does (Codex).
///
/// Absence says something too (Codex): someone a mask doesn't list is
/// hidden when it masks attendees and you're one ([`Mask::hide`]), so each
/// person either lists is taken as either's [`Mask::hide`] says, the
/// stricter, and anyone neither lists is hidden by the union when either
/// would hide them: you're an attendee in it when you're one in a meeting
/// that masks (one that doesn't mask counts as hiding no one, whatever your
/// role there). For the same reason a mask that doesn't mask shows every
/// name, so only a masking one's `named` limits the union's.
fn union(mut a: Mask, b: Mask) -> Mask {
    let old_named = |m: &Mask| {
        (m.active && m.from_roster && m.names_by_id.is_empty() && !m.named.is_empty())
            .then(|| m.named.clone())
    };
    let (old_named_a, old_named_b) = (old_named(&a), old_named(&b));
    let mut known = known_names(&a);
    known.extend(known_names(&b));
    let masks_attendees = |m: &Mask| m.active && m.viewer_attendee;
    let ids: HashSet<&String> = a.people.keys().chain(b.people.keys()).collect();
    let people: HashMap<String, Option<Masked>> = ids
        .into_iter()
        .map(|id| (id.clone(), stricter(a.hide(id), b.hide(id))))
        .collect();
    let named = match (a.active, b.active) {
        (true, false) => a.named.clone(),
        (false, true) => b.named.clone(),
        _ => a
            .named
            .iter()
            .filter(|n| b.named.contains(n))
            .cloned()
            .collect(),
    };
    let viewer_attendee = if a.active || b.active {
        masks_attendees(&a) || masks_attendees(&b)
    } else {
        a.viewer_attendee || b.viewer_attendee
    };
    a.active |= b.active;
    a.viewer_attendee = viewer_attendee;
    a.from_roster |= b.from_roster;
    if a.me.is_empty() {
        a.me = b.me;
    }
    if a.attendee.is_empty() {
        a.attendee = b.attendee;
    }
    a.people = people;
    a.named = named;
    for n in b.hidden_names {
        if !a.hidden_names.contains(&n) {
            a.hidden_names.push(n);
        }
    }
    for n in b.listed_names {
        if !a.listed_names.contains(&n) {
            a.listed_names.push(n);
        }
    }
    // (Every name either knew for someone the union hides, by the roster
    // or by the attendee fallback, their real name given you included:
    // out of the text, and not shown as a bare name; Codex.)
    for (id, n) in b.revealed {
        a.revealed.entry(id).or_insert(n);
    }
    let (names, dropped) = noted_after(std::mem::take(&mut a.names_by_id), b.names_by_id);
    a.names_by_id = names;
    let (listed, dropped_listed) = noted_after(std::mem::take(&mut a.listed_by_id), b.listed_by_id);
    a.listed_by_id = listed;
    // (A real name given you goes whatever else is shown; a roster name
    // stays where the union still shows it as someone's: a namesake shown
    // by both, as one masking alone leaves it.)
    for (id, n, real) in known {
        if hidden_now(&a, &id) {
            let f = fold(&n);
            if !real && a.named.contains(&f) {
                continue;
            }
            if !a.hidden_names.contains(&n) {
                a.hidden_names.push(n.clone());
            }
            a.named.retain(|x| *x != f);
        }
    }
    // (A mask kept before names_by_id: whose its shown names are isn't
    // known, so any of them the union no longer shows is taken out of the
    // text: the strict side.)
    for old in [old_named_a, old_named_b].into_iter().flatten() {
        for n in old {
            if !a.named.contains(&n) && !a.hidden_names.iter().any(|h| fold(h) == n) {
                a.hidden_names.push(n);
            }
        }
    }
    forget_dropped(&mut a, &dropped, &dropped_listed);
    a.post.clear();
    a
}

/// The stricter of two ways to show someone: hidden over an identity shown
/// over shown as they are (of two alike, the one first by name, so the
/// union is the same whichever way round it is taken).
fn stricter(x: Option<Masked>, y: Option<Masked>) -> Option<Masked> {
    let rank = |m: &Option<Masked>| {
        (
            m.as_ref()
                .map_or(0, |m| if m.identity_shown { 1 } else { 2 }),
            std::cmp::Reverse(m.as_ref().map(|m| m.name.clone())),
        )
    };
    if rank(&y) > rank(&x) { y } else { x }
}

/// `old` folded into `whole` (a thread's own entry, or none yet).
fn fold_into(whole: Option<Mask>, old: Mask) -> Mask {
    match whole {
        Some(whole) => union(whole, old),
        None => Mask {
            post: String::new(),
            ..old
        },
    }
}

/// At most [`KEPT_POSTS_PER_THREAD`] meetings kept by their post in
/// `thread`: the oldest beyond that are folded into the thread's own entry
/// (never dropped: their people stay masked). The folded masks, oldest
/// first.
fn bound_thread(kept: &mut HashMap<String, Mask>, thread: &str) -> Vec<Mask> {
    let t = thread.to_ascii_lowercase();
    let mut posts: Vec<String> = kept
        .keys()
        .filter(|k| key_thread(k) == t && k.contains('#'))
        .cloned()
        .collect();
    if posts.len() <= KEPT_POSTS_PER_THREAD {
        return Vec::new();
    }
    posts.sort_by_key(|k| (key_post_order(k), k.clone()));
    let extra = posts.len() - KEPT_POSTS_PER_THREAD;
    let mut out = Vec::new();
    for key in posts.into_iter().take(extra) {
        if let Some(old) = kept.remove(&key) {
            let folded = fold_into(kept.remove(&t), old.clone());
            kept.insert(t.clone(), folded);
            out.push(old);
        }
    }
    out
}

/// Publishes every view that names people again, on the Qt thread, when
/// asked from any thread (crate::backend sets it: [`on_republish`]).
static REPUBLISH: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// How many times a republish was asked ([`ask_republish`]).
static REPUBLISH_ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What publishes every view that names people again from any thread.
pub(crate) fn on_republish(republish: fn()) {
    let _ = REPUBLISH.set(republish);
}

/// Every view that names people, published again soon: the masking
/// changed where no view is published (TASK-0901).
fn ask_republish() {
    REPUBLISH_ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if let Some(republish) = REPUBLISH.get() {
        republish();
    }
}

/// How many times a republish was asked so far.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn republish_asked() -> usize {
    REPUBLISH_ASKED.load(std::sync::atomic::Ordering::SeqCst)
}

/// The call shown: its chat thread and its post there ("0" for a meeting
/// with a chat of its own), as the call slot last had it (TASK-0901).
static CALL_POST: Mutex<Option<(String, String)>> = Mutex::new(None);

/// Note the call shown's thread and post (None: no call). A channel
/// meeting's masking kept for the whole channel while its post wasn't
/// known yet (the roster can come before the call slot names the post) is
/// kept under its post from now on, and the channel's own entry is as it
/// was before (TASK-0901).
pub(crate) fn note_call_post(call: Option<(&str, &str)>) {
    let changed = note_post(call);
    if changed {
        // (The views were published with the call's masking as it was: they
        // go out again with what was kept under its post, not at the next
        // roster update; Codex.)
        ask_republish();
    }
}

/// [`note_call_post`]'s work: true when the call's masking changed.
fn note_post(call: Option<(&str, &str)>) -> bool {
    let now = call.map(|(t, p)| (t.to_ascii_lowercase(), p.to_string()));
    *CALL_POST.lock().unwrap_or_else(|e| e.into_inner()) = now.clone();
    let Some((thread, post)) = now.filter(|(_, p)| real_post(p)) else {
        return false;
    };
    let mut s = state();
    let ours = s.bare_before.as_ref().is_some_and(|(k, _)| *k == thread)
        && s.call.as_ref().is_some_and(|m| {
            m.active && m.thread.eq_ignore_ascii_case(&thread) && !real_post(&m.post)
        });
    if !ours {
        return false;
    }
    let Some((key, before)) = s.bare_before.take() else {
        return false;
    };
    match before {
        Some(b) => s.kept.insert(key, b),
        None => s.kept.remove(&key),
    };
    let Some(mut call) = s.call.clone() else {
        return false;
    };
    call.post = post;
    // What was kept under the post already (this meeting's pre-join, an
    // earlier join, from disk), or held for it while a presenter's pre-join
    // lifted it, stays learned, as set learns it: people who have left stay
    // masked (Codex).
    let post_key = meeting_key(&call.thread, &call.post);
    let kept = s
        .kept
        .get(&post_key)
        .cloned()
        .or_else(|| s.take_lifted(&post_key));
    let merged = match kept {
        Some(kept) if call.from_roster => learned(kept, call.clone()),
        Some(kept) => Mask {
            post: call.post.clone(),
            ..union(call.clone(), kept)
        },
        None => call.clone(),
    };
    if tightens(Some(&call), &merged) {
        TIGHTENED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // (The post alone changes no view: what was kept under it may.)
    let changed = merged != call;
    s.call = Some(merged.clone());
    s.kept.insert(post_key, merged.clone());
    s.bound(&merged.thread);
    if !s.owner.is_empty()
        && let Some(path) = kept_path()
    {
        save_kept_later(path, s.owner.clone(), s.to_keep());
    }
    changed
}

/// The post of the call shown in chat `thread`, when the call slot named
/// one ("0": the meeting's chat is its own); None when it isn't known.
pub(crate) fn call_post(thread: &str) -> Option<String> {
    CALL_POST
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|(t, _)| t.eq_ignore_ascii_case(thread))
        .map(|(_, p)| p.clone())
}

struct State {
    /// The call's masking.
    call: Option<Mask>,
    /// Masked meetings' chats after their call (by thread, lower case, and
    /// a channel meeting's post: [`meeting_key`]), kept on disk too, so a
    /// restart doesn't unmask their history (Codex). An entry kept before
    /// posts were (the thread alone) keeps masking the whole thread.
    kept: HashMap<String, Mask>,
    /// Whose masks `kept` holds (canonical; empty until the account is
    /// known and its kept masks read).
    owner: String,
    /// Whether the owner's kept masks are known: read for it from a file
    /// that could be read (see [`load_kept_known`]).
    known: bool,
    /// A channel call's masking kept for the whole channel because its
    /// post wasn't known yet: the channel's key and what was kept there
    /// before, put back once the post is known ([`note_call_post`]).
    bare_before: Option<(String, Option<Mask>)>,
    /// Meetings whose pre-join let go of their kept masking because it
    /// named you organizer, co-organizer or presenter ([`lift_prejoin`]):
    /// what was kept, by [`meeting_key`], the latest last, at most
    /// `PREJOIN_ASKED_KEPT`, in the kept file too ([`LIFTED_MARK`]), so a
    /// restart keeps them. Named attendee again (before
    /// joining, or in the call), the meeting's masking starts from it, so
    /// the people it hid who left meanwhile stay hidden (TASK-0901, Codex).
    lifted: Vec<(String, Mask)>,
    /// The names the joined call's people were given you before anything
    /// filtered or dropped them ([`note_call_names`]): the call's thread
    /// and the names by person, as [`note_name`] keeps them. This run
    /// only; another thread's call starts them again.
    call_names: Option<(String, HashMap<String, Vec<String>>)>,
}

/// How a masking a presenter's pre-join lifted ([`State::lifted`]) is
/// marked in the kept file: under its meeting's key behind this, so a
/// restart still has it for a demotion, and a file written before reads as
/// nothing lifted (Codex; a thread's key starts "19:").
const LIFTED_MARK: &str = "lifted:";

impl State {
    /// What goes in the kept file: the kept masks, and the lifted ones
    /// marked ([`LIFTED_MARK`]; a key kept again isn't lifted).
    fn to_keep(&self) -> HashMap<String, Mask> {
        let mut out = self.kept.clone();
        for (key, mask) in &self.lifted {
            if !self.kept.contains_key(key) {
                out.insert(format!("{LIFTED_MARK}{key}"), mask.clone());
            }
        }
        out
    }

    /// When `asked`, the kept file written again ([`to_keep`], by the
    /// writer) once an owner is known.
    fn save_if(&self, asked: bool) {
        if asked
            && !self.owner.is_empty()
            && let Some(path) = kept_path()
        {
            save_kept_later(path, self.owner.clone(), self.to_keep());
        }
    }

    /// The masking lifted for meeting `key` ([`State::lifted`]), taken.
    fn take_lifted(&mut self, key: &str) -> Option<Mask> {
        let i = self.lifted.iter().position(|(k, _)| k == key)?;
        Some(self.lifted.remove(i).1)
    }

    /// `thread`'s kept masks bounded ([`bound_thread`]); while a channel
    /// call's masking stands in for the channel's own entry
    /// (`bare_before`), what is folded goes into the entry put back too,
    /// so [`note_call_post`] doesn't lose it.
    fn bound(&mut self, thread: &str) {
        let folded = bound_thread(&mut self.kept, thread);
        let t = thread.to_ascii_lowercase();
        if let Some((key, before)) = self.bare_before.as_mut()
            && *key == t
        {
            for old in folded {
                *before = Some(fold_into(before.take(), old));
            }
        }
    }
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        call: None,
        kept: HashMap::new(),
        owner: String::new(),
        bare_before: None,
        known: false,
        lifted: Vec::new(),
        call_names: None,
    })
});

/// The kept masks on disk: a private file in OST's state folder, per
/// profile, each account's masks under its identity (canonical).
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct KeptFile {
    by_owner: HashMap<String, HashMap<String, Mask>>,
}

#[cfg(not(test))]
fn kept_path() -> Option<std::path::PathBuf> {
    super::state_file(teams_cli::profile_state::File::MeetingMasks)
}

/// Unit tests keep nothing on disk (the file's tests use their own), but
/// for a test that names a file ([`TEST_KEPT_PATH`]).
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn kept_path() -> Option<std::path::PathBuf> {
    TEST_KEPT_PATH
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// The kept file a test has the app's own writes go to (none: nothing is
/// written).
#[cfg(test)]
static TEST_KEPT_PATH: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

fn read_kept(path: &std::path::Path) -> KeptFile {
    std::fs::read(path)
        .ok()
        .and_then(|b| kept_from(&b).ok())
        .unwrap_or_default()
}

/// The kept file's bytes read, each mask [`bounded`] (a file written
/// before the bound can hold more names a person).
fn kept_from(bytes: &[u8]) -> Result<KeptFile, serde_json::Error> {
    let mut file: KeptFile = serde_json::from_slice(bytes)?;
    for kept in file.by_owner.values_mut() {
        for m in kept.values_mut() {
            *m = bounded(std::mem::take(m));
        }
    }
    Ok(file)
}

/// How often the kept file at a path was removed for good
/// ([`remove_for_good`]). Every write has the number it was asked at.
static GONE: Mutex<Vec<(std::path::PathBuf, u64)>> = Mutex::new(Vec::new());

/// Held while a write takes the kept file's place, from the look whether
/// it still may ([`GONE`]), and while the file is removed.
static IN_PLACE: Mutex<()> = Mutex::new(());

fn times_gone(path: &std::path::Path) -> u64 {
    let gone = GONE.lock().unwrap_or_else(|e| e.into_inner());
    gone.iter().find(|g| g.0 == path).map_or(0, |g| g.1)
}

/// Let `remove` remove the kept file at `path` (its account signed out, or
/// another one signed in), and no write asked before its end bring it back,
/// however long the disk holds that up: [`flush_kept`] with a limit may
/// have given up on it. A write looks at the number and takes the file's
/// place under one lock with this, so it is through before the removal or
/// finds the number changed, and drops what it has. (Counted after the
/// removal: a write asked during it may have read the file before.)
pub(crate) fn remove_for_good<R>(path: Option<&std::path::Path>, remove: impl FnOnce() -> R) -> R {
    let _place = IN_PLACE.lock().unwrap_or_else(|e| e.into_inner());
    let removed = remove();
    if let Some(path) = path {
        let mut gone = GONE.lock().unwrap_or_else(|e| e.into_inner());
        match gone.iter_mut().find(|g| g.0 == path) {
            Some(g) => g.1 += 1,
            None => gone.push((path.to_path_buf(), 1)),
        }
    }
    removed
}

/// Put `owner`'s kept masks in the file at `path` (other accounts' stay).
fn save_kept(path: &std::path::Path, owner: &str, kept: &HashMap<String, Mask>) {
    save_kept_asked(path, owner, kept, times_gone(path));
}

/// [`save_kept`], asked when the file had gone `asked` times: nothing is
/// written once it went again ([`remove_for_good`]).
fn save_kept_asked(path: &std::path::Path, owner: &str, kept: &HashMap<String, Mask>, asked: u64) {
    #[cfg(test)]
    if PANIC_WRITING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_deref()
        == Some(path)
    {
        panic!("a test's write that fails");
    }
    let mut file = read_kept(path);
    file.by_owner.insert(owner.to_string(), kept.clone());
    let may_take_its_place = || {
        let place = IN_PLACE.lock().unwrap_or_else(|e| e.into_inner());
        let place = (times_gone(path) == asked).then_some(place);
        #[cfg(test)]
        past_the_look(path);
        place
    };
    if let Ok(bytes) = serde_json::to_vec(&file)
        && let Err(e) = teams_cli::private_fs::write_private_if(path, &bytes, may_take_its_place)
    {
        tracing::warn!("couldn't keep the meetings' name masking: {e}");
    }
}

/// One owner's kept masks for the file at a path, to be written, and how
/// often that file had gone when it was asked ([`GONE`]).
type KeptWrite = (std::path::PathBuf, String, HashMap<String, Mask>, u64);

/// What waits for the kept masks' writer: the newest masks asked to be
/// written for each file and owner (one copy each, however fast they're
/// asked for: Codex security review), and who waits for word that every
/// write asked before them is done ([`flush_kept`]).
#[derive(Default)]
struct KeptQueue {
    pending: Vec<KeptWrite>,
    flushes: Vec<std::sync::mpsc::Sender<()>>,
}

static KEPT_QUEUE: Mutex<KeptQueue> = Mutex::new(KeptQueue {
    pending: Vec::new(),
    flushes: Vec::new(),
});
static KEPT_WAKE: std::sync::Condvar = std::sync::Condvar::new();

/// Whether the kept masks' writer thread runs (false: its thread couldn't
/// start; written where asked).
fn kept_writer() -> bool {
    static WRITER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WRITER.get_or_init(|| {
        std::thread::Builder::new()
            .name("meeting-masks".into())
            .spawn(|| {
                loop {
                    let (writes, flushes) = {
                        let mut q = KEPT_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                        while q.pending.is_empty() && q.flushes.is_empty() {
                            q = KEPT_WAKE.wait(q).unwrap_or_else(|e| e.into_inner());
                        }
                        (
                            std::mem::take(&mut q.pending),
                            std::mem::take(&mut q.flushes),
                        )
                    };
                    write_kept(writes);
                    for done in flushes {
                        let _ = done.send(());
                    }
                }
            })
            .is_ok()
    })
}

/// The writer's work: of the `writes` waiting, the last per file and owner.
fn write_kept(writes: Vec<KeptWrite>) {
    if writes.is_empty() {
        return;
    }
    #[cfg(test)]
    let _held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    for (path, owner, kept, asked) in latest_writes(writes.into_iter()) {
        // (A write that panics loses only itself: the writer thread goes
        // on, the writes after it are done, and whoever waits for them is
        // answered, not left waiting for good.)
        let wrote = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            save_kept_asked(&path, &owner, &kept, asked);
        }));
        if wrote.is_err() {
            tracing::warn!("couldn't keep the meetings' name masking: its write failed");
        }
    }
}

/// The file whose write a test makes fail (a panic in it).
#[cfg(test)]
static PANIC_WRITING: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

/// Held by a test to keep the writer from writing (a slow disk).
#[cfg(test)]
static WRITER_HELD: Mutex<()> = Mutex::new(());

/// The file whose next write a test stops between its look and its taking
/// the file's place: who is told that it's there, and what it waits for.
#[cfg(test)]
type Stopped = (
    std::path::PathBuf,
    std::sync::mpsc::Sender<()>,
    std::sync::mpsc::Receiver<()>,
);
#[cfg(test)]
static STOPPED_AT_THE_LOOK: Mutex<Option<Stopped>> = Mutex::new(None);

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn past_the_look(path: &std::path::Path) {
    let stopped = STOPPED_AT_THE_LOOK
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take_if(|s| s.0 == path);
    if let Some((_, there, go_on)) = stopped {
        let _ = there.send(());
        let _ = go_on.recv();
    }
}

/// How many writes for the file at `path` wait for the writer (a test's
/// count).
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn kept_pending(path: &std::path::Path) -> usize {
    KEPT_QUEUE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .pending
        .iter()
        .filter(|w| w.0 == path)
        .count()
}

/// [`save_kept`], off every lock (TASK-0901): the write is synced, too
/// slow for the call slot, where a call's post becomes known. One thread
/// writes them; what waits for it is the newest set per file and owner,
/// which replaces an older one not yet taken, so a burst of changes
/// faster than the disk holds one copy, not one per change (Codex
/// security review), and never makes the caller wait. (No thread: written
/// here.) What reads the file, or ends the process, waits for it first
/// ([`flush_kept`]).
fn save_kept_later(path: std::path::PathBuf, owner: String, kept: HashMap<String, Mask>) {
    if !kept_writer() {
        save_kept(&path, &owner, &kept);
        return;
    }
    let mut q = KEPT_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let asked = times_gone(&path);
    match q.pending.iter_mut().find(|w| w.0 == path && w.1 == owner) {
        Some(w) => (w.2, w.3) = (kept, asked),
        None => q.pending.push((path, owner, kept, asked)),
    }
    KEPT_WAKE.notify_one();
}

/// Wait until every kept mask asked to be written so far is written, at
/// most `limit` (None: as long as it takes). True when they are. (Before
/// the file is read: a load must not overtake a write, or the next save
/// would write the older set over it for good. And at quit, and before a
/// restart: what is still waiting would be lost; Codex, TASK-0901.) The
/// writer answers once it has written what waited when it was asked, and
/// whatever it was writing then.
pub(crate) fn flush_kept(limit: Option<std::time::Duration>) -> bool {
    if !kept_writer() {
        return true;
    }
    let (done, wait) = std::sync::mpsc::channel();
    {
        let mut q = KEPT_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        q.flushes.push(done);
    }
    KEPT_WAKE.notify_one();
    match limit {
        Some(limit) => wait.recv_timeout(limit).is_ok(),
        None => wait.recv().is_ok(),
    }
}

/// [`load_kept_known`], once every write asked before is in the file
/// ([`flush_kept`]: the writer never takes the state's lock, held here;
/// once per account).
fn load_kept_known_now(path: &std::path::Path, owner: &str) -> (HashMap<String, Mask>, bool) {
    flush_kept(None);
    load_kept_known(path, owner)
}

/// Of the `writes` asked for, in order, the last one for each file and
/// owner, in the order they were first asked for.
fn latest_writes(writes: impl Iterator<Item = KeptWrite>) -> Vec<KeptWrite> {
    let mut latest: Vec<KeptWrite> = Vec::new();
    for w in writes {
        match latest.iter_mut().find(|l| l.0 == w.0 && l.1 == w.1) {
            Some(l) => *l = w,
            None => latest.push(w),
        }
    }
    latest
}

/// `owner`'s kept masks in the file at `path`, and whether they are known:
/// the file could be read and has an entry for `owner`. A missing file, or
/// one without the account, gets an empty entry for it (from now on its
/// masks are kept there, so the next start knows them); one that can't be
/// read is left as it is (and nothing is known).
fn load_kept_known(path: &std::path::Path, owner: &str) -> (HashMap<String, Mask>, bool) {
    let file = match std::fs::read(path) {
        Ok(b) => match kept_from(&b) {
            Ok(f) => f,
            Err(_) => return (HashMap::new(), false),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => KeptFile::default(),
        Err(_) => return (HashMap::new(), false),
    };
    match file.by_owner.get(owner) {
        Some(kept) => (kept.clone(), true),
        None => {
            save_kept(path, owner, &HashMap::new());
            (HashMap::new(), false)
        }
    }
}

/// The account signed out in this run (its MRI): never taken as the
/// owner again, so nothing reads or writes its kept masks after its file
/// went (TASK-1222); a start's load ([`load_for_start`]) lets it go.
static SIGNED_OUT: Mutex<String> = Mutex::new(String::new());

/// Signing out of `me`: its meetings' masking forgotten, and not taken
/// again for it while the views still ask ([`SIGNED_OUT`]: said first, so
/// none that asks between the two takes it).
pub(crate) fn forget_signed_out(me: &str) {
    *SIGNED_OUT.lock().unwrap_or_else(|e| e.into_inner()) = me.to_string();
    forget();
}

/// `me` signed in while this run is still the account `last`'s (OST
/// restarts for it, once a call has ended): surely another account, `last`
/// isn't taken as the owner again and nothing more of its masking is
/// written; what was asked before is written when this returns (if the disk
/// does it in time; what it doesn't is dropped with the file:
/// [`remove_for_good`]), so its file can go with its others and stays gone
/// (TASK-1293). What the call and the views hide stays hidden, from memory.
/// (Not told for sure: only the writes are waited for.)
pub(crate) fn another_signs_in(me: &teams_cli::identity::AccountIdentity, last: &str) {
    let same = me.same_account(last);
    if last.is_empty() || same == Some(true) {
        return;
    }
    if same == Some(false) {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.owner == canon(last) {
            s.owner.clear();
        }
        *SIGNED_OUT.lock().unwrap_or_else(|e| e.into_inner()) = last.to_string();
    }
    flush_kept(Some(std::time::Duration::from_secs(5)));
}

/// An overview is in, `me` the account signed in (None: not known): a
/// sign-out's account may be taken as the owner again ([`SIGNED_OUT`]),
/// unless `me` is surely another. (The overview may be the last account's,
/// asked for before another signed in: TASK-1293.)
pub(crate) fn signed_in(me: Option<&teams_cli::identity::AccountIdentity>) {
    let mut out = SIGNED_OUT.lock().unwrap_or_else(|e| e.into_inner());
    if me.and_then(|me| me.same_account(&out)) != Some(false) {
        out.clear();
    }
}

/// Take `me` as the owner, with its kept masks from `path`, when no owner
/// is known yet (a mask kept before then stays, beside them).
fn own(s: &mut State, me: String, path: Option<&std::path::Path>) {
    if me.is_empty()
        || !s.owner.is_empty()
        || canon(&SIGNED_OUT.lock().unwrap_or_else(|e| e.into_inner())) == me
    {
        return;
    }
    let (kept, known) = path.map_or((HashMap::new(), false), |p| load_kept_known_now(p, &me));
    for (thread, mask) in kept {
        match thread.strip_prefix(LIFTED_MARK) {
            Some(key) if s.lifted.len() < PREJOIN_ASKED_KEPT => {
                if !s.lifted.iter().any(|(k, _)| k == key) {
                    s.lifted.push((key.to_string(), mask));
                }
            }
            Some(_) => {}
            None => {
                s.kept.entry(thread).or_insert(mask);
            }
        }
    }
    s.owner = me;
    s.known = known;
}

fn state() -> std::sync::MutexGuard<'static, State> {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.owner.is_empty() {
        // The account's kept masks, once it is known.
        let me = canon(&crate::backend::core_user_mri());
        own(&mut s, me, kept_path().as_deref());
    }
    s
}

/// The start, before anything kept from the last run is shown (TASK-0909):
/// this account's kept masks are loaded for `me` (the configured account;
/// the core doesn't know it yet), so what is kept of a meeting's chat shows
/// as the meeting allows from the first frame. Whether they are known: when
/// not (no file, none for this account, unreadable), nothing kept from a
/// meeting's chat may be shown ([`known`]).
pub(crate) fn load_for_start(me: &str) -> bool {
    load_for_start_in(me, kept_path().as_deref())
}

fn load_for_start_in(me: &str, path: Option<&std::path::Path>) -> bool {
    let me = canon(me);
    SIGNED_OUT.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    own(&mut s, me.clone(), path);
    !me.is_empty() && s.owner == me && s.known
}

/// Whether the signed-in account's kept masks are known (see
/// [`load_for_start`]).
pub(crate) fn known() -> bool {
    state().known
}

/// The call's masking now (inactive outside a masking meeting).
pub(crate) fn current() -> Mask {
    state().call.clone().unwrap_or_default()
}

/// The masking for chat `chat_id`'s views: the call's when it is the
/// call's meeting chat, or the one its meeting had (this session).
pub(crate) fn for_chat(chat_id: &str) -> Option<Mask> {
    let s = state();
    let t = chat_id.to_ascii_lowercase();
    let call = s.call.as_ref().filter(|m| m.is_for_chat(chat_id));
    let call_key = call.map(|m| meeting_key(&m.thread, &m.post));
    // Every meeting's kept for this chat (a channel's meetings share it),
    // the call's own aside (it is the call's newer masking), oldest first.
    let mut kept: Vec<(&String, &Mask)> = s
        .kept
        .iter()
        .filter(|(k, _)| key_thread(k) == t && call_key.as_ref() != Some(*k))
        .collect();
    kept.sort_by_key(|(k, _)| (key_post_order(k), (*k).clone()));
    let mut out = call.cloned();
    // A channel call's masking standing in for the channel's own entry
    // until its post is known: that entry as it will be put back (what
    // was folded into it meanwhile included) masks too.
    if let Some((key, Some(before))) = s.bare_before.as_ref()
        && call_key.as_ref() == Some(key)
    {
        out = out.map(|a| union(a, before.clone()));
    }
    for (_, m) in kept {
        out = Some(match out {
            None => m.clone(),
            Some(a) => union(a, m.clone()),
        });
    }
    out
}

/// A list of people (`json`, a JSON array of objects) without those whose
/// identity `mask` hides: a meeting's chat members, the call's chat
/// members and suggestions. (Who they are is the list's whole point.)
pub(crate) fn people_json(mask: Option<&Mask>, json: &str) -> String {
    let Some(mask) = mask.filter(|m| m.active) else {
        return json.to_string();
    };
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    mask.scrub(&mut v, false);
    let hidden = |p: &Value| {
        p.as_object().is_some_and(|o| {
            o.iter()
                .any(|(k, v)| id_key(k) && v.as_str().is_some_and(|s| s.starts_with(TOKEN)))
        })
    };
    match &mut v {
        Value::Array(list) => list.retain(|p| !hidden(p)),
        Value::Object(map) => {
            for list in map.values_mut() {
                if let Value::Array(list) = list {
                    list.retain(|p| !hidden(p));
                }
            }
        }
        _ => {}
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// A chat's members (`json`, a JSON array) as [`people_json`] shows them,
/// each carrying `chat_size`: how many members the chat has, the people
/// the meeting hides from you included (a count, no identities), which
/// compose's Everyone counts (Codex).
pub(crate) fn members_json(mask: Option<&Mask>, json: &str) -> String {
    let count = serde_json::from_str::<Vec<Value>>(json).map_or(0, |l| l.len());
    let shown = people_json(mask, json);
    let Ok(mut list) = serde_json::from_str::<Vec<Value>>(&shown) else {
        return shown;
    };
    for m in &mut list {
        if let Value::Object(o) = m {
            o.insert("chat_size".into(), Value::from(count));
        }
    }
    serde_json::to_string(&list).unwrap_or(shown)
}

/// Meeting Recaps' list (`json`: `{days: [{meetings: [...]}]}`), each meeting
/// as its own meeting allows (by its `threadId`): its speakers (named by
/// object id: `displayName`, `objectId`) masked by their MRI, a hidden one's
/// object id left out, then the rest of the meeting (its mentions, action
/// items) through the masking (Codex).
pub(crate) fn recap_meetings(json: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    let mut changed = false;
    let days = v.get_mut("days").and_then(Value::as_array_mut);
    for day in days.into_iter().flatten() {
        let meetings = day.get_mut("meetings").and_then(Value::as_array_mut);
        for m in meetings.into_iter().flatten() {
            let thread = m["threadId"].as_str().unwrap_or_default().to_string();
            let Some(mask) = (!thread.is_empty()).then(|| for_chat(&thread)).flatten() else {
                continue;
            };
            // (Speakers named by object id: masked by their MRI as any
            // name beside its id, their real names then out of the text.)
            if let Some(Value::Array(speakers)) = m.get_mut("speakers") {
                for s in speakers.iter_mut() {
                    if let Some(oid) = s["objectId"].as_str().filter(|o| !o.is_empty()) {
                        s["mri"] = Value::String(format!("8:orgid:{oid}"));
                    }
                }
            }
            mask.scrub(m, false);
            // (Its action items' owners: names with no identity.)
            bare_names_in(&mask, m);
            // A hidden speaker's object id goes too (their photo is looked
            // up by it).
            if let Some(Value::Array(speakers)) = m.get_mut("speakers") {
                for s in speakers.iter_mut() {
                    if s["mri"].as_str().is_some_and(|i| i.starts_with(TOKEN)) {
                        s["objectId"] = Value::String(String::new());
                        s["tenantId"] = Value::String(String::new());
                    }
                }
            }
            changed = true;
        }
    }
    if !changed {
        return json.to_string();
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// One person in a view of chat `chat_id` (a chat bubble, a banner, a
/// notification): their identity, name and the `text` that comes with
/// them, as its meeting allows.
pub(crate) fn person_in_chat(
    chat_id: &str,
    mri: &str,
    name: &str,
    text: &str,
) -> (String, String, String) {
    match for_chat(chat_id) {
        Some(mask) => person_with(&mask, mri, name, text),
        None => (mri.to_string(), name.to_string(), text.to_string()),
    }
}

/// The same in one of the call's views.
pub(crate) fn person_in_call(mri: &str, name: &str, text: &str) -> (String, String, String) {
    person_with(&current(), mri, name, text)
}

fn person_with(mask: &Mask, mri: &str, name: &str, text: &str) -> (String, String, String) {
    let mut v = serde_json::json!({ "mri": mri, "name": name, "text": text });
    mask.scrub(&mut v, false);
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    (s("mri"), s("name"), s("text"))
}

/// A list across chats (`json`, a JSON array: the activity feed, the chat
/// list) with each entry about a meeting's chat (its `chat_key`) as that
/// meeting allows.
pub(crate) fn scrub_by_chat(json: &str, chat_key: &str, sender_key: Option<&str>) -> String {
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    let mut changed = false;
    if let Value::Array(list) = &mut v {
        for e in list.iter_mut() {
            let chat = e[chat_key].as_str().unwrap_or_default().to_string();
            if let Some(mask) = (!chat.is_empty()).then(|| for_chat(&chat)).flatten() {
                mask.scrub(e, false);
                if let Some(k) = sender_key {
                    mask.bare_name(e, k);
                }
                mask.row_names(e);
                changed = true;
            }
        }
    }
    if !changed {
        return json.to_string();
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// `json` with every object in it that names its chat (`chat_key`: a
/// quick view's row, a reminder) as that chat's meeting allows, however
/// deep: the answers that gather rows from many chats (TASK-0642, the
/// audit).
pub(crate) fn scrub_rows_by_chat(json: &str, chat_key: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    fn walk(v: &mut Value, chat_key: &str, changed: &mut bool) {
        let chat = v
            .get(chat_key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if let Some(mask) = (!chat.is_empty()).then(|| for_chat(&chat)).flatten() {
            mask.scrub(v, false);
            *changed = true;
            return;
        }
        match v {
            Value::Array(list) => list.iter_mut().for_each(|e| walk(e, chat_key, changed)),
            Value::Object(map) => map.values_mut().for_each(|e| walk(e, chat_key, changed)),
            _ => {}
        }
    }
    let mut changed = false;
    walk(&mut v, chat_key, &mut changed);
    if !changed {
        return json.to_string();
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// The call's roster (`json`) as the meeting allows: each person named as
/// it shows them, their ids kept (the window acts on people by id; their
/// photo, card and chat are refused by id), and `identity_hidden` on
/// those whose identity it hides, for the views to leave them out of
/// what only makes sense with one (the private chat picker).
pub(crate) fn scrub_roster(json: &str) -> String {
    let mask = current();
    if !mask.active {
        return json.to_string();
    }
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    mask.scrub(&mut v, true);
    if let Value::Array(list) = &mut v {
        for p in list.iter_mut() {
            let id = p["id"].as_str().unwrap_or_default().to_string();
            if mask.identity_hidden(&id) {
                p["identity_hidden"] = Value::Bool(true);
            }
        }
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// The pre-join screen's facts (`json`: its `people`, whom the call's
/// roster names before you join): when the service masks any of them, the
/// meeting hides names, and they are masked as in the meeting (you not
/// yet in it, as an attendee).
pub(crate) fn scrub_prejoin(json: &str, me: &str, attendee: &str, attendee_of: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    let people = v["people"].as_array().cloned().unwrap_or_default();
    if !people
        .iter()
        .any(|p| p["identity_masked"].as_bool() == Some(true))
    {
        return json.to_string();
    }
    let mut mask = mask_of(true, &people, me, "", attendee, attendee_of);
    mask.viewer_attendee = true;
    mask.scrub(&mut v["people"], false);
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// A chat's Shared tab (`items`: api::chat_shared's items) as the chat's
/// meeting allows: who shared each (`by_name`, `by_mri`, `by_smtp`) as a
/// name beside its identity, or a bare name when it has none; the item's
/// own `name` (a file's) is not a person's and stays (the name fields'
/// audit, Codex).
pub(crate) fn shared_items(chat_id: &str, mut items: Value) -> Value {
    let Some(mask) = for_chat(chat_id).filter(|m| m.active && m.viewer_attendee) else {
        return items;
    };
    for it in items.as_array_mut().into_iter().flatten() {
        let mri = it["by_mri"].as_str().unwrap_or_default().to_string();
        let before = it["by_name"].clone();
        match mask.hide(&mri).filter(|_| person_id(&mri)) {
            Some(m) => {
                it["by_name"] = Value::String(m.name.clone());
                if !m.identity_shown {
                    it["by_mri"] = Value::String(token(&mri));
                    it["by_smtp"] = Value::String(String::new());
                }
            }
            None if !person_id(&mri) => {
                mask.bare_name(it, "by_name");
                if it["by_name"] != before {
                    it["by_smtp"] = Value::String(String::new());
                }
            }
            None => {}
        }
    }
    items
}

/// `json` (an answer with no meeting to go by: an audio recap's list or
/// captions) with the hidden names every meeting masked this session knows
/// taken out (each mask's text pass; TASK-0642).
pub(crate) fn scrub_with_every_mask(json: &str) -> String {
    let masks: Vec<Mask> = {
        let s = state();
        s.call
            .iter()
            .chain(s.kept.values())
            .filter(|m| m.active && m.viewer_attendee)
            .cloned()
            .collect()
    };
    if masks.is_empty() {
        return json.to_string();
    }
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    for mask in masks {
        mask.scrub(&mut v, false);
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// A search hit with no chat (a file's: who last changed or shared it) as
/// every meeting masked this session allows: the hidden names it knows
/// taken out of its people fields (it has no identity to go by; the name
/// fields' audit, Codex).
fn chatless_hit(map: &mut serde_json::Map<String, Value>) {
    let masks: Vec<Mask> = {
        let s = state();
        s.call
            .iter()
            .chain(s.kept.values())
            .filter(|m| m.active && m.viewer_attendee)
            .cloned()
            .collect()
    };
    for mask in masks {
        let mut people = serde_json::Map::new();
        for k in ["sender_name", "file_by"] {
            if let Some(v) = map.get(k) {
                people.insert(k.to_string(), v.clone());
            }
        }
        let mut obj = Value::Object(people);
        mask.scrub(&mut obj, false);
        if let Value::Object(people) = obj {
            map.extend(people);
        }
    }
}

/// Search results across chats (find in a chat, the search page): each
/// hit, wherever it sits in `json`, as its chat's meeting allows. A hit is
/// an object naming its chat ("thread", "thread_id", "conversation",
/// "conversation_id" or "chat_id").
pub(crate) fn scrub_hits(json: &str) -> String {
    fn walk(v: &mut Value, changed: &mut bool) {
        match v {
            Value::Array(list) => list.iter_mut().for_each(|e| walk(e, changed)),
            Value::Object(map) => {
                let chat = [
                    "thread",
                    "thread_id",
                    "conversation",
                    "conversation_id",
                    "chat_id",
                ]
                .iter()
                .find_map(|k| {
                    map.get(*k)
                        .and_then(Value::as_str)
                        .filter(|c| !c.is_empty())
                })
                .map(str::to_string);
                if let Some(mask) = chat.and_then(|c| for_chat(&c)) {
                    let mut obj = Value::Object(std::mem::take(map));
                    mask.scrub(&mut obj, false);
                    mask.bare_name(&mut obj, "sender_name");
                    if let Value::Object(m) = obj {
                        *map = m;
                    }
                    *changed = true;
                    return;
                }
                // (A file's hit: no chat to go by.)
                if map.contains_key("file_name") {
                    let before = map.clone();
                    chatless_hit(map);
                    *changed |= *map != before;
                    return;
                }
                map.values_mut().for_each(|e| walk(e, changed));
            }
            _ => {}
        }
    }
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    let mut changed = false;
    walk(&mut v, &mut changed);
    if !changed {
        return json.to_string();
    }
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// A recap's answer (`json`) with the people it names only by name
/// (RECAP_BARE_NAMES) named as chat `chat_id`'s meeting allows now: each
/// one the masking hides becomes the attendee label (bare_name).
pub(crate) fn recap_bare_names(chat_id: &str, json: &str) -> String {
    let (Some(mask), Ok(mut v)) = (for_chat(chat_id), serde_json::from_str::<Value>(json)) else {
        return json.to_string();
    };
    bare_names_in(&mask, &mut v);
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// The names a recap gives with no identity beside them, by the list that
/// holds them and their key: a transcript's speakers (recapOpen), the AI
/// notes' task owners (recapAINotes) and a Meeting Recaps meeting's action
/// item owners (recap_meetings; Codex).
const RECAP_BARE_NAMES: [(&str, &str); 4] = [
    ("transcript", "speaker"),
    ("tasks", "owner"),
    ("actionItems", "ownerName"),
    // (Only a speaker with no object id: one with an id is masked by it.)
    ("speakers", "displayName"),
];

/// `v`'s recap names with no identity (RECAP_BARE_NAMES) as `mask` shows a
/// bare name.
fn bare_names_in(mask: &Mask, v: &mut Value) {
    for (list, key) in RECAP_BARE_NAMES {
        if let Some(items) = v.get_mut(list).and_then(Value::as_array_mut) {
            items
                .iter_mut()
                .filter(|e| {
                    list != "speakers" || e["objectId"].as_str().unwrap_or_default().is_empty()
                })
                .for_each(|e| mask.bare_name(e, key));
        }
    }
}

/// `json` (one of chat `chat_id`'s views) as its meeting allows.
pub(crate) fn scrub_chat_json(chat_id: &str, json: &str) -> String {
    let Some(mask) = for_chat(chat_id) else {
        return json.to_string();
    };
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    mask.scrub(&mut v, false);
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// A quote going back into a compose box (a message that couldn't go, or
/// a kept draft's: 0.6.1), as chat `chat_id`'s meeting allows: it was
/// rebuilt from the stored message, so its author is the real one. The box
/// only shows it; Send rebuilds it from the stored message by its id
/// (set_reply_quote). The draft's own text, the user's, isn't touched.
pub(crate) fn shown_quote(chat_id: &str, quote: &Value) -> Value {
    let mut q = quote.clone();
    if let Some(mask) = for_chat(chat_id).filter(|_| !q.is_null()) {
        mask.scrub(&mut q, false);
    }
    q
}

/// A kept compose box's quote (`quote_json`, as the box held it when its
/// chat was left: Conversation's keptBoxes) back in that box, as chat
/// `chat_id`'s meeting allows now (shown_quote): the masking may have
/// begun since it was kept. JSON in, JSON out; what isn't a quote comes
/// back as null, so the box shows nothing it can't mask.
pub(crate) fn shown_quote_json(chat_id: &str, quote_json: &str) -> String {
    let quote = serde_json::from_str::<Value>(quote_json)
        .ok()
        .filter(Value::is_object)
        .unwrap_or(Value::Null);
    shown_quote(chat_id, &quote).to_string()
}

/// A message's box `draft` (draft_json's form) handed back to its box in
/// `chat_id` (compose_returned): its quote as the meeting chat allows; the
/// rest as it is.
pub(crate) fn shown_draft(chat_id: &str, draft: &Value) -> Value {
    let mut d = draft.clone();
    if d.get("quote").is_some() {
        d["quote"] = shown_quote(chat_id, &d["quote"]);
    }
    d
}

/// `json` (one of the call's views) as the meeting allows.
pub(crate) fn scrub_call_json(json: &str, keep_ids: bool) -> String {
    let mask = current();
    if !mask.active {
        return json.to_string();
    }
    let Ok(mut v) = serde_json::from_str::<Value>(json) else {
        return json.to_string();
    };
    mask.scrub(&mut v, keep_ids);
    serde_json::to_string(&v).unwrap_or_else(|_| json.to_string())
}

/// Set when a masking change hides more than before (tightens); taken by
/// crate::backend::republish_people_views, which then closes what QML
/// copied while it showed more (every open popup).
static TIGHTENED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether a masking change hid more since it was last taken.
pub(crate) fn take_tightened() -> bool {
    TIGHTENED.swap(false, std::sync::atomic::Ordering::SeqCst)
}

/// Whether `now` hides something `before` (the same meeting's masking
/// before it, if any) showed: masking that begins, a viewer demoted to
/// attendee, a person newly hidden (or newly shown only as "Attendee
/// (name)"), a name newly taken out of the text, or a name the roster no
/// longer shows as it is.
fn tightens(before: Option<&Mask>, now: &Mask) -> bool {
    if !now.active || !now.viewer_attendee {
        return false;
    }
    let Some(before) = before.filter(|b| b.active && b.viewer_attendee) else {
        return true;
    };
    let hidden = |m: Option<Masked>| m.is_some_and(|m| !m.identity_shown);
    now.people
        .keys()
        .any(|id| hidden(now.hide(id)) && !hidden(before.hide(id)))
        || now
            .people
            .keys()
            .any(|id| now.hide(id).is_some() && before.hide(id).is_none())
        || now
            .hidden_names
            .iter()
            .chain(&now.listed_names)
            .any(|n| !before.hidden_names.contains(n) && !before.listed_names.contains(n))
        || before.named.iter().any(|n| !now.named.contains(n))
}

/// Set the call's masking (the Qt thread, as the roster or capabilities
/// change); whether it changed.
pub(crate) fn set(mut mask: Mask) -> bool {
    let mut s = state();
    // (Whether what a presenter's pre-join lifted was taken: the file
    // must lose its mark too, whatever is kept.)
    let held = s.lifted.len();
    // (A call that ended without its post: what it kept for the whole
    // channel stays so.)
    if !mask.active {
        s.bare_before = None;
    }
    // What the meeting taught before: the call's masking for it, else the
    // one kept for its chat.
    if mask.active && !mask.thread.is_empty() {
        let key = meeting_key(&mask.thread, &mask.post);
        let before = s
            .call
            .as_ref()
            .filter(|m| m.active && meeting_key(&m.thread, &m.post) == key)
            .cloned()
            .or_else(|| s.kept.get(&key).cloned())
            .or_else(|| s.take_lifted(&key));
        // (The names the call's people were given you, as the pre-join's
        // are learned: note_call_names; Codex.)
        if let Some((_, names)) = s
            .call_names
            .as_ref()
            .filter(|(t, _)| t.eq_ignore_ascii_case(&mask.thread))
        {
            mask = learn_names_shown(mask, names);
        }
        if let Some(before) = before {
            mask = learned(before, mask);
        }
    }
    let took = s.lifted.len() != held;
    if s.call.as_ref() == Some(&mask) {
        s.save_if(took);
        return false;
    }
    // Whether it hides more than the masking before it for this meeting:
    // what QML copied while it showed more goes (take_tightened).
    let key = meeting_key(&mask.thread, &mask.post);
    let before = s
        .call
        .as_ref()
        .filter(|m| meeting_key(&m.thread, &m.post) == key)
        .or_else(|| s.kept.get(&key));
    if tightens(before, &mask) {
        TIGHTENED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // (A mask made from no roster, with nothing learned before, says
    // nothing about the meeting: nothing is kept from it. Yourself alone
    // is a roster: that meeting's chat stays masked.)
    if mask.active && !mask.thread.is_empty() && (mask.from_roster || !mask.people.is_empty()) {
        // (A channel meeting whose post isn't known yet: kept for the whole
        // channel until it is, what was there before noted, and kept there
        // together with it (union, the stricter of the two for each
        // person): someone an earlier meeting in the channel hid and this
        // one shows stays hidden in the channel's history whether the call
        // ends before its post is known or OST stops while it runs, with
        // the file holding only what's kept (Codex security review). The
        // call itself reads its own masking, `call`.)
        let kept = if is_channel(&mask.thread) && !real_post(&mask.post) {
            if s.bare_before.as_ref().is_none_or(|(k, _)| *k != key) {
                let before = s.kept.get(&key).cloned();
                s.bare_before = Some((key.clone(), before));
            }
            match s.bare_before.as_ref().and_then(|(_, b)| b.clone()) {
                Some(b) => Mask {
                    thread: mask.thread.clone(),
                    post: mask.post.clone(),
                    ..union(b, mask.clone())
                },
                None => mask.clone(),
            }
        } else {
            s.bare_before = None;
            mask.clone()
        };
        s.kept.insert(key, kept);
        s.bound(&mask.thread);
        s.save_if(true);
    } else {
        s.save_if(took);
    }
    s.call = Some(mask);
    true
}

/// A meeting's masking learned before joining it (the pre-join's preheat:
/// its capability hides names, its people, your role there; TASK-0901),
/// kept for the meeting's chat as a joined call's is, so its chat opened
/// before joining is masked too (Teams leaves that chat as the service
/// gives it; OST masks it as the meeting will), merged with what was kept
/// for it before as set merges (people who left stay masked; Codex). Not
/// while the meeting's own call masking is up, and not from no roster (a
/// roster of only you is one; Codex). True when what's kept changed.
pub(crate) fn keep_prejoin(mask: Mask) -> bool {
    let mut s = state();
    let key = meeting_key(&mask.thread, &mask.post);
    if !mask.active
        || key.is_empty()
        || (!mask.from_roster && mask.people.is_empty())
        || s.call
            .as_ref()
            .is_some_and(|m| m.active && meeting_key(&m.thread, &m.post) == key)
    {
        return false;
    }
    // (What a presenter's pre-join let go of comes back to learn from.)
    let kept = s.kept.get(&key).cloned();
    let before = kept.clone().or_else(|| s.take_lifted(&key));
    let mask = match before {
        Some(b) => learned(b, mask),
        None => mask,
    };
    if kept.as_ref() == Some(&mask) {
        return false;
    }
    // (Against what masked the chat until now: what was lifted masked
    // nothing on screen, it only teaches; Codex.)
    if tightens(kept.as_ref(), &mask) {
        TIGHTENED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    let thread = mask.thread.clone();
    s.kept.insert(key, mask);
    s.bound(&thread);
    if !s.owner.is_empty()
        && let Some(path) = kept_path()
    {
        save_kept_later(path, s.owner.clone(), s.to_keep());
    }
    true
}

/// [`keep_prejoin`] for a Keep from an older pre-join request than the
/// newest that asked about the meeting ([`prejoin_step_counts`]): its
/// roster is older than what's kept, so it isn't taken as the meeting's
/// people now; it is merged in strictly ([`union`]: whatever either hides
/// stays hidden), into what a presenter's pre-join lifted if that is where
/// the meeting's masking is (Codex, TASK-0901). True when what's kept
/// changed.
pub(crate) fn keep_prejoin_stale(mask: Mask) -> bool {
    let mut s = state();
    let key = meeting_key(&mask.thread, &mask.post);
    if !mask.active
        || key.is_empty()
        || (!mask.from_roster && mask.people.is_empty())
        || s.call
            .as_ref()
            .is_some_and(|m| m.active && meeting_key(&m.thread, &m.post) == key)
    {
        return false;
    }
    // (union forgets the post: the meeting's, as given.)
    let post = mask.post.clone();
    if let Some((_, lifted)) = s.lifted.iter_mut().find(|(k, _)| *k == key) {
        *lifted = union(std::mem::take(lifted), mask);
        lifted.post = post;
        s.save_if(true);
        return false;
    }
    let before = s.kept.get(&key).cloned();
    let mut mask = match before.clone() {
        Some(b) => union(b, mask),
        None => mask,
    };
    mask.post = post;
    if before.as_ref() == Some(&mask) {
        return false;
    }
    if tightens(before.as_ref(), &mask) {
        TIGHTENED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    let thread = mask.thread.clone();
    s.kept.insert(key, mask);
    s.bound(&thread);
    if !s.owner.is_empty()
        && let Some(path) = kept_path()
    {
        save_kept_later(path, s.owner.clone(), s.to_keep());
    }
    true
}

/// The meeting with post `post` in chat `thread` names you organizer,
/// co-organizer or presenter in its pre-join (TASK-0901): what was kept
/// for it stops masking its chat, as a word that it doesn't hide names
/// would, but is held ([`State::lifted`]) for a demotion before or after
/// joining to start from (Codex). Only from the newest pre-join request
/// that asked about it, and not over the call's own masking for it. True
/// when something stopped masking.
pub(crate) fn lift_prejoin(thread: &str, post: &str, request: u64) -> bool {
    if !prejoin_step_counts(thread, post, request, true) {
        tracing::info!("pre-join: an older answer for the meeting, its masking stays");
        return false;
    }
    let call = current();
    if call.active && meeting_key(&call.thread, &call.post) == meeting_key(thread, post) {
        return false;
    }
    let Some(key) = unkeep_key(thread, Some(post)) else {
        return false;
    };
    let mut s = state();
    let Some(mask) = s.kept.remove(&key) else {
        return false;
    };
    s.lifted.retain(|(k, _)| *k != key);
    s.lifted.push((key, mask));
    if s.lifted.len() > PREJOIN_ASKED_KEPT {
        s.lifted.remove(0);
    }
    if !s.owner.is_empty()
        && let Some(path) = kept_path()
    {
        save_kept_later(path, s.owner.clone(), s.to_keep());
    }
    true
}

/// The key [`unkeep`] removes for chat `thread` and post `post`: the
/// meeting's, or a meeting chat's own thread when its post isn't known.
fn unkeep_key(thread: &str, post: Option<&str>) -> Option<String> {
    let t = thread.to_ascii_lowercase();
    match post {
        Some(p) if real_post(p) => Some(meeting_key(&t, p)),
        _ if t.starts_with("19:meeting_") => Some(t),
        _ => None,
    }
}

/// The meeting with post `post` in chat `thread` says it no longer hides
/// names (its own capability, explicitly): the masking kept for that
/// meeting goes, on disk too (Codex). Only that meeting's: another meeting
/// in the same channel keeps its own (TASK-0901, Codex), and so does what
/// is kept for the thread as a whole (kept before posts were, or folded
/// in). A meeting whose post isn't known removes nothing, unless its chat
/// is a meeting's own (`19:meeting_…`). True when there was one.
pub(crate) fn unkeep(thread: &str, post: Option<&str>) -> bool {
    let Some(key) = unkeep_key(thread, post) else {
        return false;
    };
    let mut s = state();
    // (Nor is what a presenter's pre-join lifted held for it any more, on
    // disk too.)
    let held = s.lifted.len();
    s.lifted.retain(|(k, _)| *k != key);
    let lifted = s.lifted.len() != held;
    let removed = s.kept.remove(&key).is_some();
    if (removed || lifted)
        && !s.owner.is_empty()
        && let Some(path) = kept_path()
    {
        save_kept_later(path, s.owner.clone(), s.to_keep());
    }
    removed
}

/// The newest pre-join request (its number) that asked about each meeting
/// ([`meeting_key`]), the most recently asked last, at most
/// `PREJOIN_ASKED_KEPT`.
static PREJOIN_ASKED: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());
const PREJOIN_ASKED_KEPT: usize = 64;

/// Pre-join request `request` heard about the meeting with post `post` in
/// chat `thread` (TASK-0901): notes it, and says whether it is the newest
/// request that asked about that meeting. A Forget or a lift counts only
/// then, so an older answer ("shows names") coming in after a newer one
/// ("hides") drops nothing; an older Keep is merged in strictly
/// ([`keep_prejoin_stale`]: it only hides more; Codex).
pub(crate) fn prejoin_step_counts(thread: &str, post: &str, request: u64, forget: bool) -> bool {
    let key = meeting_key(thread, post);
    let mut asked = PREJOIN_ASKED.lock().unwrap_or_else(|e| e.into_inner());
    let newest = asked.iter().find(|(k, _)| *k == key).map(|&(_, r)| r);
    let stale = newest.is_some_and(|n| n > request);
    if forget && stale {
        return false;
    }
    asked.retain(|(k, _)| *k != key);
    asked.push((key, newest.map_or(request, |n| n.max(request))));
    if asked.len() > PREJOIN_ASKED_KEPT {
        asked.remove(0);
    }
    !stale
}

/// A pre-join's Forget (calling::forget_prejoin_mask): the meeting's kept
/// masking goes ([`unkeep`]) when the step counts
/// ([`prejoin_step_counts`]) and the call's own masking isn't that
/// meeting's. True when something was removed.
pub(crate) fn forget_prejoin(thread: &str, post: &str, request: u64) -> bool {
    if !prejoin_step_counts(thread, post, request, true) {
        tracing::info!("pre-join: an older answer for the meeting, its masking stays");
        return false;
    }
    let call = current();
    if call.active && meeting_key(&call.thread, &call.post) == meeting_key(thread, post) {
        return false;
    }
    unkeep(thread, Some(post))
}

/// Whether `id` is one of this session's tokens for a hidden person
/// (only a masked view has them).
pub(crate) fn identity_hidden_token(id: &str) -> bool {
    id.starts_with(TOKEN)
}

/// Forget everything (signing out: the next account starts with no
/// meeting's masking). What's on disk stays, under its account: it comes
/// back when that account signs in again, and its meetings' history with it.
pub(crate) fn forget() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.call = None;
    s.kept.clear();
    s.owner.clear();
    s.known = false;
    s.bare_before = None;
    s.lifted.clear();
    s.call_names = None;
    drop(s);
    PREJOIN_ASKED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear();
    note_call_post(None);
}

/// The account's views went (a refused sign-in, another account's):
/// [`forget`], unless a call of it is still on (`call_on`). That goes on
/// showing people, so it keeps what its meeting hides, and what the
/// meetings before it did, until OST restarts at its end (the same account
/// back meanwhile goes on with it; TASK-1337).
pub(crate) fn forget_with_the_views(call_on: bool) {
    if !call_on {
        forget();
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "backend_identity_mask_tests.rs"]
mod tests;
/// Also held by a test that puts a call in the call slot: its post is the
/// one shown ([`note_call_post`]).
#[cfg(test)]
pub(super) use tests::SHARED as MASKING_TESTS;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "backend_identity_mask_branch_tests.rs"]
mod branch_tests;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "backend_identity_mask_accent_tests.rs"]
mod accent_tests;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "backend_identity_mask_edge_tests.rs"]
mod edge_tests;
