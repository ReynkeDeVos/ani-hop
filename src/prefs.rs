//! Settings: audio, skipping openings/endings, autoplay, preloading and unwatched ratings.
//!
//! Each per-show setting keeps a choice of its own only while it differs from Settings' global
//! choice, so changing the default in Settings carries over to every show that follows it.
//! On disk these live in `ani::config_dir()` (`audio.json`, `no-skip`/`skip.json`,
//! `autoplay`/`autoplay.json`, `unwatched-ratings`/`unwatched-ratings.json`, `preload`) so
//! multiple ani-hop windows stay in sync.

use crate::ani;
use crate::menu::Item;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// What a show's row says when its choice differs from every show's.
pub const OWN: &str = "this show only";

/// What a show plays with, as (key, label, the label for a narrow row). The provider has
/// Japanese and English audio, both with English subtitles, which mpv shows or keeps hidden
/// (v switches).
pub const AUDIO: [(&str, &str, &str); 4] = [
    ("raw", "Japanese · no subtitles", "no subs"),
    ("sub", "Japanese · English subtitles", "subtitled"),
    ("dub", "English dub", "dubbed"),
    ("dub+sub", "English dub · English subtitles", "dub + subs"),
];

/// What to call `audio` on a row: the label, and one that says the same on a narrow row.
pub fn audio_names(audio: &str) -> (&'static str, &'static str) {
    let known = AUDIO.iter().find(|a| a.0 == audio);
    known.map_or(("", ""), |a| (a.1, a.2))
}

pub fn dub(audio: &str) -> bool {
    audio.starts_with("dub")
}

pub fn subs(audio: &str) -> bool {
    audio.ends_with("sub")
}

/// Whether a downloaded episode starts with its subtitles hidden. What the file is counts,
/// not what the show is set to now: a Japanese one keeps them unless none are wanted at all.
pub fn hide_subs(audio: &str, dub_file: bool) -> bool {
    audio == "raw" || (dub_file && !subs(audio))
}

/// A yes-or-no setting that applies globally in Settings and can be overridden per show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    /// Whether mpv jumps over openings and endings. Its chapters mark them either way.
    Skip,
    /// Whether an episode played to its end saves it watched and plays the next.
    Autoplay,
    /// Whether unwatched episodes show their AniDB rating (watched episodes always do).
    Ratings,
}

impl Toggle {
    pub const ALL: [Toggle; 3] = [Toggle::Skip, Toggle::Autoplay, Toggle::Ratings];

    pub const fn key(self) -> &'static str {
        match self {
            Toggle::Skip => "skip",
            Toggle::Autoplay => "autoplay",
            Toggle::Ratings => "ratings",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    /// (menu label, toast name, suffix when switched on).
    pub const fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            // short enough for its on/off at 80 columns
            Toggle::Skip => ("Skip openings/endings", "Skipping openings and endings", ""),
            Toggle::Autoplay => (
                "Autoplay next episode",
                "Autoplay",
                " · an episode that ends is marked watched",
            ),
            Toggle::Ratings => ("Unwatched ratings", "Unwatched episode ratings", ""),
        }
    }

    const fn files(self) -> (&'static str, bool, &'static str) {
        match self {
            // flag_on = false: absence of `no-skip` means skipping is on (for existing installs)
            Toggle::Skip => ("no-skip", false, "skip.json"),
            Toggle::Autoplay => ("autoplay", true, "autoplay.json"),
            Toggle::Ratings => ("unwatched-ratings", true, "unwatched-ratings.json"),
        }
    }
}

/// All per-show settings resolved once for one show, plus which ones differ from Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShowPrefs {
    pub audio: &'static str,
    pub audio_own: bool,
    pub skip: bool,
    pub skip_own: bool,
    pub autoplay: bool,
    pub autoplay_own: bool,
    pub ratings: bool,
    pub ratings_own: bool,
}

impl ShowPrefs {
    pub fn dub(self) -> bool {
        dub(self.audio)
    }

    /// The "♪  Playback…" row on a show's page: shows audio, plus any per-show toggle
    /// overrides so nothing hides behind the submenu.
    pub fn playback_row(self, key: &str) -> Item {
        let (label, short) = audio_names(self.audio);
        let toggles = [
            ("skip", self.skip, self.skip_own),
            ("autoplay", self.autoplay, self.autoplay_own),
            ("ratings", self.ratings, self.ratings_own),
        ];
        let own = toggles.iter().filter(|t| t.2);
        let own: Vec<String> = own.map(|t| format!("{} {}", t.0, on_off(t.1))).collect();
        let own = own.join(" · ");
        let mut it = Item::new(key, "♪  Playback…", label);
        it.short = short.into();
        if !own.is_empty() {
            it.hint = format!("{short} · {own} · {OWN}");
            // overrides first so narrow 80-column rows drop trailing audio rather than hiding them
            it.short = match self.audio_own {
                true => format!("{short} · {own}"),
                false => format!("{own} · {short}"),
            };
        } else if self.audio_own {
            it.hint = format!("{label} · {OWN}");
        }
        it
    }
}

pub fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// Kept in files read anew each time, so multiple ani-hops stay in sync.
pub struct Prefs {
    dir: PathBuf,
}

impl Prefs {
    pub fn disk() -> Self {
        let dir = ani::config_dir();
        Prefs { dir }
    }

    #[cfg(test)]
    pub fn in_dir(dir: PathBuf) -> Self {
        Prefs { dir }
    }

    /// A test's own, so parallel ones share no config files.
    #[cfg(test)]
    pub fn memory() -> Self {
        let dir = ani::scratch("prefs");
        let _ = fs::remove_dir_all(&dir); // left by an earlier run with this process ID
        Prefs { dir }
    }

    pub fn for_show(&self, id: u64) -> ShowPrefs {
        let audio = self.audio(Some(id));
        let on = |toggle| self.toggle(toggle, Some(id));
        let own = |toggle| self.toggle_own(toggle, Some(id)).is_some();
        ShowPrefs {
            audio,
            audio_own: audio != self.audio(None),
            skip: on(Toggle::Skip),
            skip_own: own(Toggle::Skip),
            autoplay: on(Toggle::Autoplay),
            autoplay_own: own(Toggle::Autoplay),
            ratings: on(Toggle::Ratings),
            ratings_own: own(Toggle::Ratings),
        }
    }

    /// A show's audio (None: the default): its own choice, else the default, else ani-cli's
    /// ANI_CLI_MODE.
    pub fn audio(&self, id: Option<u64>) -> &'static str {
        audio_in(&ani::read_json(&self.dir.join("audio.json")), id)
    }

    /// Sets audio for show `id` (None: global default). Returns true when a show's choice now
    /// matches the default and follows it again.
    pub fn set_audio(&mut self, id: Option<u64>, audio: &str) -> std::io::Result<bool> {
        let mut follows = false;
        ani::edit_json(&self.dir.join("audio.json"), |all| {
            follows = choose_audio(all, id, audio);
        })?;
        Ok(follows)
    }

    /// Show `id`'s value for `toggle` (None: every show's).
    pub fn toggle(&self, toggle: Toggle, id: Option<u64>) -> bool {
        self.toggle_own(toggle, id).unwrap_or_else(|| {
            let (flag, flag_on, _) = toggle.files();
            self.dir.join(flag).exists() == flag_on
        })
    }

    /// What show `id` has of its own for `toggle`, if it differs from Settings.
    pub fn toggle_own(&self, toggle: Toggle, id: Option<u64>) -> Option<bool> {
        let id = id?.to_string();
        let shows: HashMap<String, bool> = ani::read_json(&self.dir.join(toggle.files().2));
        shows.get(&id).copied()
    }

    /// Sets `toggle` for show `id` (None: every show). Returns true when a show's choice now
    /// matches Settings and follows it again.
    pub fn set_toggle(
        &mut self,
        toggle: Toggle,
        id: Option<u64>,
        on: bool,
    ) -> std::io::Result<bool> {
        let (flag, flag_on, shows_file) = toggle.files();
        // every show's first: if that fails, the shows' own still differ from it
        if id.is_none() {
            self.write_flag(flag, on == flag_on)?;
        }
        let all = self.toggle(toggle, None);
        ani::edit_json(&self.dir.join(shows_file), |shows| {
            set_override(shows, id, on, &all);
        })?;
        Ok(id.is_some() && on == all)
    }

    fn write_flag(&self, name: &str, present: bool) -> std::io::Result<()> {
        let path = self.dir.join(name);
        match present {
            true => fs::create_dir_all(&self.dir).and_then(|()| fs::write(path, "")),
            false => ani::remove(&path),
        }
    }

    /// Whether the next episode's stream is fetched ahead (Settings): off saves the requests.
    pub fn preload(&self) -> bool {
        self.dir.join("preload").exists()
    }

    pub fn set_preload(&mut self, on: bool) -> std::io::Result<()> {
        self.write_flag("preload", on)
    }

    /// The row for choosing show `id`'s audio (None: every show's), saying the one now: shorter
    /// where the row is narrow.
    pub fn audio_item(&self, label: &str, id: Option<u64>) -> Item {
        let audio = self.audio(id);
        let (hint, short) = audio_names(audio);
        let mut it = Item::new("audio", label, hint);
        it.short = short.into();
        if id.is_some() && audio != self.audio(None) {
            it.hint = format!("{} · {OWN}", it.hint);
        }
        it
    }

    /// A yes-or-no setting's row, for show `id` (None: every show).
    pub fn toggle_item(&self, toggle: Toggle, id: Option<u64>) -> Item {
        let state = on_off(self.toggle(toggle, id));
        let mut it = Item::new(toggle.key(), toggle.words().0, state);
        if self.toggle_own(toggle, id).is_some() {
            it.hint = format!("{state} · {OWN}");
            it.short = state.into();
        }
        it
    }
}

/// A show keeps a choice of its own only while it differs from every show's (`default`).
fn set_override<T: PartialEq>(map: &mut HashMap<String, T>, id: Option<u64>, val: T, default: &T) {
    match id {
        Some(id) if val == *default => {
            map.remove(&id.to_string());
        }
        Some(id) => {
            map.insert(id.to_string(), val);
        }
        None => map.retain(|_, own| own != &val),
    }
}

fn audio_in(all: &HashMap<String, String>, id: Option<u64>) -> &'static str {
    let known = |a: Option<&String>| {
        AUDIO
            .iter()
            .map(|k| k.0)
            .find(|k| a.is_some_and(|a| a == k))
    };
    let env = std::env::var("ANI_CLI_MODE").is_ok_and(|m| m == "dub");
    known(id.and_then(|i| all.get(&i.to_string())))
        .or_else(|| known(all.get("all")))
        .unwrap_or(if env { "dub" } else { "sub" })
}

/// A show keeps an audio choice of its own only while it differs from the default.
/// Returns true when a show's choice now matches the default.
fn choose_audio(all: &mut HashMap<String, String>, id: Option<u64>, audio: &str) -> bool {
    let default = audio_in(all, None).to_string();
    set_override(all, id, audio.to_string(), &default);
    if id.is_none() {
        all.insert("all".into(), audio.to_string());
    }
    id.is_some() && audio == default
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_show_keeps_its_own_toggle_only_while_it_differs() {
        let dir = std::env::temp_dir().join(format!("ani-hop-prefs-toggle-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        // writing a flag on a brand-new config directory creates it instead of failing ENOENT
        let mut p = Prefs::in_dir(dir.clone());
        assert!(!p.toggle(Toggle::Autoplay, None) && !p.toggle(Toggle::Autoplay, Some(1)));
        assert!(!p.set_toggle(Toggle::Autoplay, None, true).unwrap());
        assert!(p.toggle(Toggle::Autoplay, None));
        assert!(!p.set_toggle(Toggle::Autoplay, None, false).unwrap());
        // per-show override
        assert!(!p.set_toggle(Toggle::Autoplay, Some(1), true).unwrap());
        assert_eq!(
            (
                p.toggle(Toggle::Autoplay, Some(1)),
                p.toggle_own(Toggle::Autoplay, Some(1)),
                p.toggle(Toggle::Autoplay, Some(2))
            ),
            (true, Some(true), false)
        );
        p.set_toggle(Toggle::Autoplay, None, true).unwrap();
        assert_eq!(
            p.toggle_own(Toggle::Autoplay, Some(1)),
            None,
            "show 1 matches every show's now and follows it"
        );
        assert!(p.toggle(Toggle::Autoplay, Some(2)));
        assert!(!p.set_toggle(Toggle::Autoplay, Some(2), false).unwrap());
        assert!(
            p.set_toggle(Toggle::Autoplay, Some(2), true).unwrap(),
            "reports following Settings again"
        );
        assert_eq!(
            p.toggle_own(Toggle::Autoplay, Some(2)),
            None,
            "back to every show's, nothing of its own left"
        );
        p.set_toggle(Toggle::Autoplay, None, false).unwrap();
        p.set_toggle(Toggle::Autoplay, None, false).unwrap();
        assert!(
            !p.toggle(Toggle::Autoplay, Some(1)),
            "switching off twice is fine"
        );
        // Skip defaults to on (flag_on = false, creates `no-skip` when turned off)
        assert!(p.toggle(Toggle::Skip, None));
        p.set_toggle(Toggle::Skip, None, false).unwrap();
        assert!(!p.toggle(Toggle::Skip, None) && dir.join("no-skip").exists());
        // Unwatched ratings defaults to off, supports global + per-show override
        assert!(!p.toggle(Toggle::Ratings, None) && !p.toggle(Toggle::Ratings, Some(1)));
        p.set_toggle(Toggle::Ratings, Some(1), true).unwrap();
        assert!(p.toggle(Toggle::Ratings, Some(1)) && !p.toggle(Toggle::Ratings, Some(2)));
        p.set_toggle(Toggle::Ratings, None, true).unwrap();
        assert!(dir.join("unwatched-ratings").exists());
        assert_eq!(p.toggle_own(Toggle::Ratings, Some(1)), None);
        assert!(p.toggle(Toggle::Ratings, Some(2)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audio_per_show_only_while_it_differs() {
        let mut all = HashMap::from([("all".to_string(), "sub".to_string())]);
        assert!(!choose_audio(&mut all, Some(1), "dub"));
        assert_eq!(
            (audio_in(&all, Some(1)), audio_in(&all, Some(2))),
            ("dub", "sub")
        );
        choose_audio(&mut all, None, "dub");
        assert_eq!(
            all.len(),
            1,
            "show 1 matches the default now and follows it"
        );
        choose_audio(&mut all, None, "raw");
        assert_eq!(audio_in(&all, Some(1)), "raw");
        assert!(!choose_audio(&mut all, Some(1), "dub+sub"));
        assert!(choose_audio(&mut all, Some(1), "raw"));
        assert_eq!(all.len(), 1, "back to the default, nothing of its own left");
        all.insert("2".into(), "klingon".into());
        assert_eq!(audio_in(&all, Some(2)), "raw", "unknown choices fall back");
        assert!(dub("dub+sub") && subs("dub+sub") && !subs("dub") && subs("sub") && !dub("raw"));
        // downloaded: Japanese files keep their subtitles under "English dub"
        assert!(!hide_subs("dub", false) && hide_subs("dub", true) && hide_subs("raw", false));
        assert!(!hide_subs("dub+sub", true) && !hide_subs("sub", true));
    }

    #[test]
    fn playback_row_surfaces_per_show_skip_and_autoplay_overrides() {
        let mut p = Prefs::memory();
        p.set_audio(None, "sub").unwrap();
        p.set_toggle(Toggle::Skip, None, false).unwrap();
        let plain = p.for_show(1).playback_row("playback");
        assert_eq!(plain.hint, "Japanese · English subtitles");
        assert_eq!(plain.short, "subtitled");

        p.set_toggle(Toggle::Skip, Some(1), true).unwrap();
        let skip = p.for_show(1).playback_row("playback");
        assert_eq!(skip.hint, "subtitled · skip on · this show only");
        assert_eq!(skip.short, "skip on · subtitled");

        p.set_audio(Some(1), "dub").unwrap();
        p.set_toggle(Toggle::Autoplay, Some(1), true).unwrap();
        p.set_toggle(Toggle::Ratings, Some(1), true).unwrap();
        let all = p.for_show(1).playback_row("playback");
        assert_eq!(
            all.hint,
            "dubbed · skip on · autoplay on · ratings on · this show only"
        );
        assert_eq!(all.short, "dubbed · skip on · autoplay on · ratings on");
    }
}
