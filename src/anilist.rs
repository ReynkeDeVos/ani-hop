use crate::related::{Link, Linked, Series};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const API: &str = "https://graphql.anilist.co";

/// Set from the viewer's AniList title-language preference.
pub static ENGLISH_TITLES: AtomicBool = AtomicBool::new(false);

const MEDIA: &str = "id idMal title { romaji english } synonyms coverImage { extraLarge color }
  episodes status format season seasonYear averageScore genres description(asHtml: false)
  studios { edges { isMain node { name } } } nextAiringEpisode { episode airingAt }
  trailer { id site } mediaListEntry { id status progress }";

/// Shows per AniList page, the most it hands out at once.
pub const PER_PAGE: usize = 50;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Media {
    pub id: u64,
    pub id_mal: Option<u64>,
    pub title: Title,
    pub synonyms: Vec<String>,
    pub cover_image: Cover,
    pub episodes: Option<u32>,
    pub status: Option<String>,
    pub format: Option<String>,
    pub season: Option<String>,
    pub season_year: Option<u32>,
    pub average_score: Option<u32>,
    pub genres: Vec<String>,
    pub description: Option<String>,
    pub studios: Studios,
    pub next_airing_episode: Option<Airing>,
    pub trailer: Option<Trailer>,
    pub media_list_entry: Option<Entry>,
    /// when it started, which only a series is asked for: many specials have no season
    pub start_date: StartDate,
    /// where ani-cli listed a show AniList didn't provide (its episodes stay empty)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_cli: Option<crate::source::Source>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StartDate {
    pub year: Option<u32>,
    pub month: Option<u32>,
    pub day: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Title {
    pub romaji: Option<String>,
    pub english: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Cover {
    pub extra_large: Option<String>,
    pub color: Option<String>,
}

/// Every studio with whether it made the show: AniList ignores `studios(isMain: true)` in
/// list and relation queries (Frieren from a list: Toho, MADHOUSE, Shogakukan, …), so
/// `main` picks them here. A cache from before has none until it refreshes.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Studios {
    pub edges: Vec<Studio>,
}

impl Studios {
    pub fn main(&self) -> impl Iterator<Item = &str> {
        (self.edges.iter())
            .filter(|e| e.is_main)
            .map(|e| e.node.name.as_str())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Studio {
    pub is_main: bool,
    pub node: Name,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Name {
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Airing {
    pub episode: u32,
    /// when it airs, in seconds since 1970; 0 in a cache from before 0.7, which kept only
    /// how long it was from then
    #[serde(default)]
    pub airing_at: i64,
}

impl Airing {
    /// Seconds until it airs at `now` (seconds since 1970); None once it has, or if unknown.
    pub fn left(&self, now: i64) -> Option<i64> {
        (self.airing_at > 0)
            .then(|| self.airing_at - now)
            .filter(|s| *s > 0)
    }
}

pub fn since_1970() -> Duration {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default()
}

/// Seconds since 1970.
pub fn now() -> i64 {
    since_1970().as_secs() as i64
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Trailer {
    pub id: Option<String>,
    pub site: Option<String>,
}

impl Trailer {
    /// Watch URL on YouTube or Dailymotion, if site and id are valid.
    pub fn url(&self) -> Option<String> {
        let id = self.id.as_deref().map(str::trim).filter(|id| {
            !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        })?;
        match self.site.as_deref()?.to_ascii_lowercase().as_str() {
            "youtube" => Some(format!("https://www.youtube.com/watch?v={id}")),
            "dailymotion" => Some(format!("https://www.dailymotion.com/video/{id}")),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    pub status: String,
    pub progress: u32,
}

/// Ids from here up are shows only ani-cli's provider knows (AniList's are 32-bit Ints).
const ANI_CLI_ONLY: u64 = 1 << 63;

impl Media {
    /// A show found through ani-cli alone. The id hashes the search and the entry, not the
    /// shown name, so the same pick has it again next time and a provider's own "X (2)" can't
    /// take a numbered one's.
    pub fn from_ani_cli(name: &str, at: crate::source::Source) -> Media {
        let key = format!("{}\n{}\n{}", at.query, at.title, at.nth);
        let hash = crate::ani::fnv1a(key.as_bytes());
        Media {
            id: ANI_CLI_ONLY | hash,
            title: Title {
                romaji: Some(name.into()),
                english: None,
            },
            ani_cli: Some(at),
            ..Default::default()
        }
    }

    /// Its titles as AniList has them.
    pub fn own_titles(&self) -> impl Iterator<Item = &String> {
        let titles = [&self.title.romaji, &self.title.english];
        titles.into_iter().flatten()
    }

    /// Those, and the other names it goes by.
    pub fn titles(&self) -> impl Iterator<Item = &String> {
        self.own_titles().chain(&self.synonyms)
    }

    pub fn on_anilist(&self) -> bool {
        self.id < ANI_CLI_ONLY
    }

    /// Out completely.
    pub fn finished(&self) -> bool {
        self.status.as_deref() == Some("FINISHED")
    }

    /// How many episodes it has, once that can't change anymore.
    pub fn final_count(&self) -> Option<usize> {
        self.episodes
            .filter(|_| self.finished())
            .map(|n| n as usize)
    }

    /// How many episodes it has, "?" while that's unknown.
    pub fn total(&self) -> String {
        self.episodes.map_or("?".into(), |n| n.to_string())
    }

    pub fn trailer_url(&self) -> Option<String> {
        self.trailer.as_ref().and_then(Trailer::url)
    }

    pub fn name(&self) -> &str {
        let (romaji, english) = (self.title.romaji.as_deref(), self.title.english.as_deref());
        let pick = if ENGLISH_TITLES.load(Ordering::Relaxed) {
            english.or(romaji)
        } else {
            romaji.or(english)
        };
        pick.unwrap_or("?")
    }

    /// Episodes that are out right now (None = unknown, 0 before the first one airs). A list
    /// from the cache may say an episode is next that has aired since.
    pub fn released(&self) -> Option<u32> {
        let out = |a: &Airing| match a.airing_at > 0 && a.airing_at <= now() {
            true => a.episode,
            false => a.episode.saturating_sub(1),
        };
        let unscheduled = match self.status.as_deref() {
            Some("NOT_YET_RELEASED") => Some(0),
            _ => self.episodes,
        };
        self.next_airing_episode.as_ref().map(out).or(unscheduled)
    }
}

/// How long a request gets, unless it asks for less.
const LIMIT: Duration = Duration::from_secs(20);

/// One agent for everything: its connections stay open, so a poster after the first skips
/// the TLS handshake (165 ms -> 46 ms measured here).
fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(LIMIT))
            .user_agent("ani-hop")
            .build()
            .into()
    })
}

/// Where `url` redirects to, without following it.
pub fn location(url: &str) -> Result<String, String> {
    let res = agent()
        .get(url)
        .config()
        .max_redirects(0)
        .build()
        .call()
        .map_err(|e| e.to_string())?;
    let to = res.headers().get("location").and_then(|l| l.to_str().ok());
    to.map(str::to_string)
        .ok_or_else(|| format!("HTTP {}", res.status()))
}

/// Plain GET, e.g. cover images (from AniList's CDN, which has no request limit).
pub fn fetch(url: &str) -> Result<Vec<u8>, String> {
    fetch_within(url, LIMIT)
}

/// `fetch` for what mustn't hold up anything for long.
pub fn fetch_within(url: &str, limit: Duration) -> Result<Vec<u8>, String> {
    let req = agent()
        .get(url)
        .config()
        .timeout_global(Some(limit))
        .build();
    let mut res = req.call().map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("HTTP {}", res.status()));
    }
    let body = res.body_mut().with_config().limit(20 << 20);
    body.read_to_vec().map_err(|e| e.to_string())
}

/// What an episode is called and is about.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EpInfo {
    pub title: String,
    pub about: String,
    /// its number in its TheTVDB season, which goes on from the first part's when TheTVDB
    /// counts a season split in two on AniList as one
    #[serde(default)]
    pub number: Option<u32>,
    /// when it first aired, as ani.zip has it ("1999-12-15", empty if it doesn't); None in a
    /// cache from before air dates, which is then fetched again
    #[serde(default)]
    pub aired: Option<String>,
    /// its TheTVDB season (0 if TheTVDB has none for it: a recap, a special, one not sorted
    /// in yet); None in a cache from before seasons, which is then fetched again
    #[serde(default)]
    pub season: Option<u32>,
    /// its AniDB rating from ani.zip in tenths (1..=100, 0 if ani.zip has none); None in a
    /// cache from before ratings, which is then fetched again
    #[serde(default)]
    pub rating: Option<u8>,
}

impl EpInfo {
    /// Its title and summary once it's watched; before, they'd give things away (its air date
    /// doesn't).
    pub fn told(&self, watched: bool) -> (&str, &str) {
        match watched {
            true => (&self.title, &self.about),
            false => ("", ""),
        }
    }

    /// Its AniDB rating in tenths (1..=100) when `show` is true (watched, or the unwatched
    /// ratings setting is on); hidden otherwise so a spike doesn't give away where a turn comes.
    pub fn rated(&self, show: bool) -> Option<u8> {
        self.rating.filter(|&r| show && r > 0)
    }
}

/// An AniDB rating in tenths (86 -> "8.6", 100 -> "10.0").
pub fn rating_text(tenths: u8) -> String {
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Parses an ani.zip episode rating (e.g. "8.63" or 8.63) into tenths (1..=100), or 0 when
/// missing or out of range.
fn parse_rating(v: &Value) -> u8 {
    let r = v
        .as_str()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .or_else(|| v.as_f64());
    match r {
        Some(r) if r.is_finite() && r > 0.0 && r <= 10.0 => {
            (r * 10.0).round().clamp(1.0, 100.0) as u8
        }
        _ => 0,
    }
}

/// Titles and summaries of every episode, from ani.zip (keyed by AniList id, one request a
/// show, served from Cloudflare's cache) as AniList has none per episode.
pub fn episodes(id: u64) -> Result<HashMap<String, EpInfo>, String> {
    let bytes = fetch(&format!("https://api.ani.zip/mappings?anilist_id={id}"))?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    Ok(episode_info(&v))
}

fn episode_info(v: &Value) -> HashMap<String, EpInfo> {
    // AniDB writes ` for '
    let tidy = |s: Option<&str>| s.unwrap_or("").replace('`', "'").trim().to_string();
    let eps = v["episodes"].as_object().into_iter().flatten();
    eps.map(|(ep, e)| {
        let title = tidy(e["title"]["en"].as_str().or(e["title"]["x-jat"].as_str()));
        let about = e["overview"].as_str().or(e["summary"].as_str());
        let info = EpInfo {
            title: if title == format!("Episode {ep}") {
                String::new()
            } else {
                title
            },
            about: tidy(about.and_then(|a| a.split("\nSource:").next())),
            number: e["episodeNumber"].as_u64().map(|n| n as u32),
            aired: Some(tidy(e["airdate"].as_str())),
            season: Some(e["seasonNumber"].as_u64().unwrap_or(0) as u32),
            rating: Some(parse_rating(&e["rating"])),
        };
        (ep.clone(), info)
    })
    .collect()
}

/// What a JSON list holds, nothing if it isn't one.
fn each(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

fn parsed<T: DeserializeOwned>(v: &Value) -> Result<T, String> {
    T::deserialize(v).map_err(|e| e.to_string())
}

/// Until when AniList asked us to hold off; every API call waits for it.
static PAUSED_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

/// Seconds to hold off after a response: what a 429 says, or until the window resets once
/// only a few requests are left (AniList allows 90 a minute, at times just 30).
fn backoff(
    status: u16,
    retry_after: Option<u64>,
    remaining: Option<u64>,
    reset: Option<u64>,
    now: u64,
) -> Option<u64> {
    match (status, remaining) {
        (429, _) => Some(retry_after.unwrap_or(60)),
        (_, Some(r)) if r < 3 => Some(reset.map_or(60, |t| t.saturating_sub(now)).max(1)),
        _ => None,
    }
}

/// What `browse` finds for `query`, then for it `folded`: AniList finds no original "Pokémon"
/// for "Pokémon", nor anything for "JoJo’s", but folding loses some as typed ("Sōsō no Furīren"
/// finds Frieren, "Soso no Furiren" nothing).
fn matches(
    query: &str,
    mut browse: impl FnMut(&str) -> Result<Vec<Media>, String>,
) -> Result<Vec<Media>, String> {
    let mut shows = browse(query)?;
    let folded = folded(query);
    if folded != query {
        match browse(&folded) {
            Ok(mut more) => {
                more.retain(|m| shows.iter().all(|s| s.id != m.id));
                shows.extend(more);
            }
            // not "no shows": the search that may have found some failed
            Err(e) if shows.is_empty() => return Err(e),
            Err(_) => {}
        }
    }
    Ok(shows)
}

#[derive(Clone)]
pub struct Client {
    pub token: Option<String>,
}

impl Client {
    fn gql(&self, query: &str, variables: Value) -> Result<Value, String> {
        let body = json!({ "query": query, "variables": variables });
        for _ in 0..3 {
            let until = *PAUSED_UNTIL.lock().unwrap();
            if let Some(wait) = until.and_then(|t| t.checked_duration_since(Instant::now())) {
                std::thread::sleep(wait);
            }
            let mut req = agent().post(API).header("Accept", "application/json");
            if let Some(t) = &self.token {
                req = req.header("Authorization", format!("Bearer {t}"));
            }
            let mut res = req
                .send_json(&body)
                .map_err(|_| "Can't reach AniList".to_string())?;
            let num = |k: &str| res.headers().get(k)?.to_str().ok()?.parse::<u64>().ok();
            let now = since_1970().as_secs();
            let status = res.status().as_u16();
            let (retry, left, reset) = (
                num("retry-after"),
                num("x-ratelimit-remaining"),
                num("x-ratelimit-reset"),
            );
            if let Some(secs) = backoff(status, retry, left, reset, now) {
                // of two answers that come together, the longer pause counts
                let until = Some(Instant::now() + Duration::from_secs(secs));
                let mut paused = PAUSED_UNTIL.lock().unwrap();
                *paused = until.max(*paused);
            }
            if status == 429 {
                continue;
            }
            let mut res: Value = res.body_mut().read_json().map_err(|_| {
                format!("AniList: unexpected response (HTTP {status}), try again later")
            })?;
            if let Some(err) = res["errors"][0]["message"].as_str() {
                return Err(format!("AniList: {err}"));
            }
            return Ok(res["data"].take());
        }
        Err("AniList: too many requests, try again in a minute".into())
    }

    /// Who's logged in: (id, name, whether they read English titles).
    pub fn viewer(&self) -> Result<(u64, String, bool), String> {
        let d = self.gql(
            "{ Viewer { id name options { titleLanguage } } }",
            json!({}),
        )?;
        let v = &d["Viewer"];
        let lang = v["options"]["titleLanguage"].as_str().unwrap_or("");
        Ok((
            v["id"].as_u64().unwrap_or(0),
            v["name"].as_str().unwrap_or("?").to_string(),
            lang.starts_with("ENGLISH"),
        ))
    }

    /// `sort` is an AniList MediaSort, e.g. TRENDING_DESC; pages count from 1.
    pub fn browse(
        &self,
        sort: &str,
        search: Option<&str>,
        page: u32,
    ) -> Result<Vec<Media>, String> {
        let q = format!(
            "query($sort: [MediaSort], $search: String, $page: Int) {{ Page(page: $page, perPage: {PER_PAGE}) {{
               media(type: ANIME, sort: $sort, search: $search, isAdult: false) {{ {MEDIA} }} }} }}"
        );
        let d = self.gql(
            &q,
            json!({ "sort": [sort], "search": search, "page": page }),
        )?;
        parsed(&d["Page"]["media"])
    }

    /// AniList's best matches for `query`, then the ones for it `folded`, see `matches`.
    pub fn search(&self, query: &str, page: u32) -> Result<Vec<Media>, String> {
        matches(query, |q| self.browse("SEARCH_MATCH", Some(q), page))
    }

    /// The shows with these AniList ids as AniList has them now: their list entries too, so
    /// downloads saved weeks ago show the progress of today.
    pub fn shows(&self, ids: &[u64]) -> Result<Vec<Media>, String> {
        let q = format!(
            "query($ids: [Int]) {{ Page(perPage: {PER_PAGE}) {{ media(id_in: $ids, type: ANIME) {{ {MEDIA} }} }} }}"
        );
        let mut all = Vec::new();
        for ids in ids.chunks(PER_PAGE) {
            let d = self.gql(&q, json!({ "ids": ids }))?;
            all.extend(parsed::<Vec<Media>>(&d["Page"]["media"])?);
        }
        Ok(all)
    }

    pub fn list(&self, user: u64, status: &str) -> Result<Vec<Media>, String> {
        let q = format!(
            "query($user: Int, $status: MediaListStatus) {{
               MediaListCollection(userId: $user, type: ANIME, status: $status, sort: UPDATED_TIME_DESC) {{
                 lists {{ entries {{ media {{ {MEDIA} }} }} }} }} }}"
        );
        let d = self.gql(&q, json!({ "user": user, "status": status }))?;
        let lists = each(&d["MediaListCollection"]["lists"]);
        // a show in a custom list comes again in its status list
        let mut seen = HashSet::new();
        lists
            .flat_map(|l| each(&l["entries"]))
            .map(|e| parsed(&e["media"]))
            .filter(|r: &Result<Media, String>| r.as_ref().map_or(true, |m| seen.insert(m.id)))
            .collect()
    }

    /// The show that goes on where `id` ends as more of the same series (not a movie or a
    /// special), if AniList has one.
    fn sequel(&self, id: u64) -> Result<Option<Media>, String> {
        let q = format!(
            "query($id: Int) {{ Media(id: $id) {{ relations {{ edges {{ relationType node {{ type {MEDIA} }} }} }} }} }}"
        );
        let d = self.gql(&q, json!({ "id": id }))?;
        let mut edges = each(&d["Media"]["relations"]["edges"]);
        let next = edges.find(|e| {
            let n = &e["node"];
            e["relationType"] == "SEQUEL"
                && n["type"] == "ANIME"
                && matches!(n["format"].as_str(), Some("TV" | "TV_SHORT" | "ONA"))
        });
        next.map(|e| parsed(&e["node"])).transpose()
    }

    /// The shows `ids` with what each one links to, through which a series is walked.
    fn linked(&self, ids: &[u64]) -> Result<Vec<Linked>, String> {
        // the links' own fields stay few: AniList answers more than this with a 500, or nested
        // deeper with empty links
        let q = format!(
            "query($ids: [Int]) {{ Page(perPage: {PER_PAGE}) {{
               media(id_in: $ids, type: ANIME, isAdult: false) {{ {MEDIA}
                 startDate {{ year month day }}
                 relations {{ edges {{ relationType node {{ id type format isAdult }} }} }} }} }} }}"
        );
        linked_shows(&self.gql(&q, json!({ "ids": ids }))?)
    }

    /// Whether AniList links show `id` to another one worth going to.
    pub fn has_related(&self, id: u64) -> Result<bool, String> {
        Ok((self.linked(&[id])?.iter()).any(|l| !l.links.is_empty()))
    }

    /// Every show `id` leads to through what it links to, itself too.
    pub fn series(&self, id: u64) -> Result<Series, String> {
        crate::related::walk(id, |ids| self.linked(ids))
    }

    /// The sequels a provider that lists `m`'s split cours as one show runs on into, up to
    /// its episode `last`, each with the episodes before it.
    pub fn parts(&self, m: &Media, last: u32) -> Result<Vec<(u32, Media)>, String> {
        let first = |id| Ok(episodes(id)?.get("1").and_then(|e| e.number));
        follow_sequels(m, last, |id| self.sequel(id), first)
    }
}

/// The user's list, written one change at a time by entries.rs.
impl crate::entries::AniList for Client {
    fn entry(&self, media: u64) -> Result<Option<Entry>, String> {
        let q = "query($id: Int) { Media(id: $id) { mediaListEntry { id status progress } } }";
        let d = self.gql(q, json!({ "id": media }))?;
        parsed(&d["Media"]["mediaListEntry"])
    }

    fn save(
        &self,
        media: u64,
        status: Option<&str>,
        progress: Option<u32>,
    ) -> Result<Entry, String> {
        let q = "mutation($id: Int, $status: MediaListStatus, $progress: Int) {
                   SaveMediaListEntry(mediaId: $id, status: $status, progress: $progress) { id status progress } }";
        // AniList rejects explicit nulls here, so only send what is set
        let mut vars = json!({ "id": media });
        if let Some(s) = status {
            vars["status"] = json!(s);
        }
        if let Some(p) = progress {
            vars["progress"] = json!(p);
        }
        let d = self.gql(q, vars)?;
        parsed(&d["SaveMediaListEntry"])
    }

    fn remove(&self, entry: u64) -> Result<(), String> {
        let q = "mutation($id: Int) { DeleteMediaListEntry(id: $id) { deleted } }";
        self.gql(q, json!({ "id": entry })).map(|_| ())
    }
}

/// The links worth following. The others only share a character (One Piece has Dragon Ball Z).
const FOLLOWED: [&str; 9] = [
    "PREQUEL",
    "SEQUEL",
    "PARENT",
    "SIDE_STORY",
    "SUMMARY",
    "ALTERNATIVE",
    "SPIN_OFF",
    "COMPILATION",
    "CONTAINS",
];

/// The shows in an answer to `Client::linked`, each with the links worth following: not a
/// manga it adapts, a music video, or an adult show (which ani-cli can't play).
fn linked_shows(d: &Value) -> Result<Vec<Linked>, String> {
    each(&d["Page"]["media"])
        .map(|m| {
            let show: Media = parsed(m)?;
            let link = |e: &Value| {
                let (relation, n) = (e["relationType"].as_str()?, &e["node"]);
                let wanted = FOLLOWED.contains(&relation)
                    && n["type"] == "ANIME"
                    && n["format"] != "MUSIC"
                    && n["isAdult"] != true;
                let to = n["id"].as_u64().filter(|to| wanted && *to != show.id)?;
                let relation = relation.to_string();
                Some(Link { relation, to })
            };
            let links = each(&m["relations"]["edges"]).filter_map(link).collect();
            Ok(Linked { show, links })
        })
        .collect()
}

/// Sequels after `m` until they reach episode `last`. None unless they have all finished
/// airing, add up to `last` exactly, and TheTVDB (through ani.zip, `first`) numbers each
/// one's first episode as the provider does: a provider's extra episode (a recap, an OVA)
/// mustn't count as the next season's first, which the first episodes of one still airing
/// could pass for.
fn follow_sequels(
    m: &Media,
    last: u32,
    mut sequel: impl FnMut(u64) -> Result<Option<Media>, String>,
    mut first: impl FnMut(u64) -> Result<Option<u32>, String>,
) -> Result<Vec<(u32, Media)>, String> {
    let mut parts: Vec<(u32, Media)> = Vec::new();
    let mut end = m.episodes.unwrap_or(last);
    // a few requests at most, even for a long run of seasons
    while end < last && parts.len() < 8 {
        let id = parts.last().map_or(m.id, |p| p.1.id);
        let Some(next) = sequel(id)? else { break };
        let Some(n) = next.final_count() else { break };
        let before = end;
        end = before + n as u32;
        parts.push((before, next));
    }
    if end != last {
        return Ok(Vec::new());
    }
    for (before, p) in &parts {
        if first(p.id)? != Some(before + 1) {
            return Ok(Vec::new());
        }
    }
    Ok(parts)
}

/// `query` as typed on a plain keyboard: no accents, straight quotes, half-width letters.
/// Japanese stays, AniList finds it as it is.
fn folded(query: &str) -> String {
    let char = |c: char| match c {
        '‘' | '’' => '\'',
        '“' | '”' => '"',
        '\u{3000}' => ' ',
        // full-width ASCII ("Ｓｔｅｉｎｓ；Ｇａｔｅ")
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        c => nucleo_matcher::chars::normalize(c),
    };
    query.chars().map(char).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_server_that_never_answers_only_holds_up_a_fetch_for_its_limit() {
        use std::time::{Duration, Instant};
        // connects, and then there's silence
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", silent.local_addr().unwrap());
        let since = Instant::now();
        assert!(super::fetch_within(&url, Duration::from_millis(50)).is_err());
        assert!(since.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_show_links_only_to_what_can_be_played_as_part_of_its_series() {
        let edge = |relation: &str, id: u64, kind: &str, format: &str, adult: bool| {
            serde_json::json!({ "relationType": relation, "node": {
                "id": id, "type": kind, "format": format, "isAdult": adult } })
        };
        let answer = serde_json::json!({ "Page": { "media": [
            { "id": 21, "title": { "romaji": "ONE PIECE" }, "relations": { "edges": [
                edge("SIDE_STORY", 1, "ANIME", "MOVIE", false),
                edge("SEQUEL", 2, "ANIME", "TV", false),
                edge("PREQUEL", 3, "ANIME", "ONA", false),
                edge("ALTERNATIVE", 4, "ANIME", "OVA", false),
                edge("ADAPTATION", 5, "MANGA", "MANGA", false),
                edge("SOURCE", 6, "MANGA", "MANGA", false),
                edge("CHARACTER", 7, "ANIME", "TV", false),
                edge("OTHER", 8, "ANIME", "SPECIAL", false),
                edge("SIDE_STORY", 9, "ANIME", "MUSIC", false),
                edge("SPIN_OFF", 10, "ANIME", "TV", true),
                edge("SEQUEL", 21, "ANIME", "TV", false),
            ] } },
            { "id": 22, "relations": { "edges": [] } },
        ] } });
        let shows = super::linked_shows(&answer).unwrap();
        let to: Vec<u64> = shows[0].links.iter().map(|l| l.to).collect();
        assert_eq!(to, [1, 2, 3, 4]);
        assert_eq!(shows[0].links[1].relation, "SEQUEL");
        assert_eq!((shows[0].show.id, shows[0].show.name()), (21, "ONE PIECE"));
        assert!(shows[1].links.is_empty());
    }

    #[test]
    fn searches_again_as_typed_on_a_plain_keyboard() {
        let folded = super::folded;
        assert_eq!(folded("Pokémon"), "Pokemon");
        assert_eq!(folded("Sōsō no Furīren"), "Soso no Furiren");
        assert_eq!(
            folded("JoJo’s Bizarre Adventure"),
            "JoJo's Bizarre Adventure"
        );
        assert_eq!(folded("Ｓｔｅｉｎｓ；Ｇａｔｅ"), "Steins;Gate");
        for same in ["葬送のフリーレン", "HUNTER×HUNTER", "Re:Zero"] {
            assert_eq!(folded(same), same);
        }
    }

    #[test]
    fn a_failed_second_search_is_no_empty_result() {
        let show = |id| super::Media {
            id,
            ..Default::default()
        };
        let ids = |query: &str, first: &[u64], second: Result<&[u64], String>| {
            let mut answers = vec![second, Ok(first)];
            let found = super::matches(query, |_| {
                let ids = answers.pop().unwrap()?;
                Ok(ids.iter().map(|id| show(*id)).collect())
            });
            found.map(|shows| shows.iter().map(|m| m.id).collect::<Vec<_>>())
        };
        let offline = || Err("Can't reach AniList".to_string());
        assert_eq!(ids("Pokémon", &[1, 2], Ok(&[2, 3])), Ok(vec![1, 2, 3]));
        assert_eq!(ids("Pokémon", &[1], offline()), Ok(vec![1]));
        assert_eq!(
            ids("JoJo’s", &[], offline()).unwrap_err(),
            "Can't reach AniList"
        );
        assert_eq!(ids("Naruto", &[], offline()), Ok(vec![]), "asked once");
    }

    #[test]
    fn episodes_past_a_split_season_are_its_sequels() {
        use super::Media;
        let show = |id: u64, episodes: Option<u32>| Media {
            id,
            episodes,
            status: Some("FINISHED".into()),
            ..Default::default()
        };
        // Attack on Titan Season 3, its Part 2 (maybe still airing, with the episode next),
        // then The Final Season
        let chain = |airing: Option<u32>| {
            let mut p2 = show(104_578, Some(10));
            if let Some(episode) = airing {
                p2.status = Some("RELEASING".into());
                p2.next_airing_episode = Some(super::Airing {
                    episode,
                    airing_at: super::now() + 3600,
                });
            }
            move |id: u64| {
                Ok(match id {
                    99_147 => Some(p2.clone()),
                    104_578 => Some(show(110_277, Some(16))),
                    _ => None,
                })
            }
        };
        let s3 = show(99_147, Some(12));
        // TheTVDB counts Season 3 Part 2 on from 13, The Final Season from 1
        let tvdb = |id| {
            Ok(match id {
                104_578 => Some(13),
                _ => Some(1),
            })
        };
        let ids = |last: u32, airing: Option<u32>| {
            let parts = super::follow_sequels(&s3, last, chain(airing), tvdb).unwrap();
            (parts.iter()).map(|(b, m)| (*b, m.id)).collect::<Vec<_>>()
        };
        assert_eq!(ids(22, None), [(12, 104_578)]);
        assert_eq!(ids(38, None), [], "TheTVDB starts The Final Season over");
        assert_eq!(ids(15, None), [], "13 to 15 aren't all of Part 2");
        // a recap as 13 could pass for the first episode of one still airing
        assert_eq!(ids(13, Some(2)), []);
        assert_eq!(ids(15, Some(4)), [], "not until it has finished");
        let s1 = show(16_498, Some(25));
        let next_season = |_| Ok(Some(show(20_958, Some(12))));
        let numbered = |_| Ok(Some(26));
        let found = super::follow_sequels(&s1, 37, next_season, numbered).unwrap();
        assert_eq!(found.len(), 1, "a season TheTVDB counts on from 26");
        let restarts = |_| Ok(Some(1));
        let found = super::follow_sequels(&s1, 37, next_season, restarts).unwrap();
        assert!(found.is_empty(), "a season of its own");
        assert_eq!(ids(40, None), [], "past the last sequel");
        let unknown = |_| Ok(Some(show(104_578, None)));
        assert!(
            super::follow_sequels(&s3, 13, unknown, tvdb)
                .unwrap()
                .is_empty()
        );
        let no_more = |_| Ok(None);
        assert!(
            super::follow_sequels(&s3, 13, no_more, tvdb)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn reads_episode_titles_and_summaries() {
        let v = serde_json::json!({ "episodes": {
            "1": { "title": { "en": "The Journey`s End", "x-jat": "Bouken no Owari" },
                   "summary": "It`s over.\nSource: Crunchyroll", "airdate": "2023-09-29",
                   "seasonNumber": 1, "rating": "8.63" },
            "2": { "title": { "x-jat": "Betsu ni" }, "overview": "Magic lessons.", "episodeNumber": 14,
                   "rating": "10.00" },
            "3": { "rating": 7.0 },
            "4": { "rating": "0.00" },
            "5": { "rating": "bad" },
            "S1": { "title": { "en": "Episode S1" } },
        }});
        let eps = super::episode_info(&v);
        assert_eq!(eps["1"].title, "The Journey's End");
        assert_eq!(eps["1"].about, "It's over.");
        assert_eq!(
            (eps["2"].title.as_str(), eps["2"].about.as_str()),
            ("Betsu ni", "Magic lessons.")
        );
        assert_eq!((eps["1"].number, eps["2"].number), (None, Some(14)));
        // a cache from before air dates has None, a show without one an empty date
        assert_eq!(eps["1"].aired.as_deref(), Some("2023-09-29"));
        assert_eq!(eps["2"].aired.as_deref(), Some(""));
        // and the same for seasons: None from before them, 0 for an episode without one
        assert_eq!((eps["1"].season, eps["2"].season), (Some(1), Some(0)));
        // and for AniDB ratings: tenths (0 when missing or invalid), hidden until watched
        assert_eq!(
            [
                eps["1"].rating,
                eps["2"].rating,
                eps["3"].rating,
                eps["4"].rating,
                eps["5"].rating,
                eps["S1"].rating,
            ],
            [Some(86), Some(100), Some(70), Some(0), Some(0), Some(0)]
        );
        assert_eq!(eps["1"].rated(true), Some(86));
        assert_eq!(eps["1"].rated(false), None);
        assert_eq!(eps["4"].rated(true), None);
        assert_eq!(super::rating_text(86), "8.6");
        assert_eq!(super::rating_text(100), "10.0");
        assert_eq!(super::rating_text(70), "7.0");
        // an older disk cache without rating deserializes as None so it refetches
        let old: super::EpInfo =
            serde_json::from_str(r#"{"title":"Old","about":"","aired":"","season":1}"#).unwrap();
        assert_eq!(old.rating, None);
        assert_eq!(old.rated(true), None);
        assert_eq!(
            (eps["S1"].title.as_str(), eps["S1"].about.as_str()),
            ("", "")
        );
    }

    #[test]
    fn ani_cli_shows_keep_their_id_and_stay_off_anilist() {
        let at = |query: &str| crate::source::Source {
            query: query.into(),
            index: 2,
            title: "Hunter x Hunter".into(),
            nth: 2,
            episodes: Vec::new(),
        };
        let m = super::Media::from_ani_cli("Hunter x Hunter (2)", at("hunter x hunter"));
        // saved in resolved.json, audio.json and downloads.json, so it must never change
        assert_eq!(m.id, 10_198_325_430_496_578_357);
        let other = super::Media::from_ani_cli("Hunter x Hunter (2)", at("hunter"));
        assert_ne!(m.id, other.id);
        assert!(!m.on_anilist() && super::Media::default().on_anilist());
        assert_eq!(m.name(), "Hunter x Hunter (2)");
        let back: super::Media = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(back.id, m.id); // above 2^53
        assert_eq!(back.ani_cli.unwrap().index, 2);
        let anilist = serde_json::to_string(&super::Media::default()).unwrap();
        assert!(!anilist.contains("aniCli"));
        let old: super::Media = serde_json::from_str(r#"{"id": 1}"#).unwrap();
        assert!(old.ani_cli.is_none());
    }

    #[test]
    fn an_episode_that_aired_since_the_list_was_cached_is_out() {
        let airing = |at| super::Airing {
            episode: 5,
            airing_at: at,
        };
        let now = super::now();
        assert_eq!(airing(now + 90).left(now), Some(90));
        assert_eq!(
            airing(now - 90).left(now),
            None,
            "aired since: no countdown"
        );
        assert_eq!(airing(0).left(now), None, "a cache from before 0.7");
        let show = |at| super::Media {
            episodes: Some(12),
            next_airing_episode: Some(airing(at)),
            ..Default::default()
        };
        assert_eq!(show(now + 90).released(), Some(4));
        assert_eq!(show(now - 90).released(), Some(5));
        assert_eq!(show(0).released(), Some(4));
        let old: super::Airing =
            serde_json::from_str(r#"{"episode": 5, "timeUntilAiring": 90}"#).unwrap();
        assert_eq!((old.episode, old.airing_at), (5, 0));
    }

    #[test]
    fn nothing_is_out_before_the_first_episode_airs() {
        let now = super::now();
        let show = |status: &str, episodes, at: Option<i64>| super::Media {
            status: Some(status.into()),
            episodes,
            next_airing_episode: at.map(|airing_at| super::Airing {
                episode: 1,
                airing_at,
            }),
            ..Default::default()
        };
        let upcoming = |episodes, at| show("NOT_YET_RELEASED", episodes, at).released();
        assert_eq!(upcoming(Some(12), None), Some(0), "announced, no date yet");
        assert_eq!(upcoming(None, None), Some(0));
        assert_eq!(upcoming(Some(12), Some(now + 90)), Some(0));
        assert_eq!(
            upcoming(Some(12), Some(now - 90)),
            Some(1),
            "a cache from before it aired"
        );
        assert_eq!(
            upcoming(Some(12), Some(0)),
            Some(0),
            "a cache from before 0.7"
        );
        assert_eq!(show("RELEASING", Some(12), None).released(), Some(12));
        assert_eq!(show("FINISHED", Some(12), None).released(), Some(12));
        assert_eq!(super::Media::default().released(), None);
    }

    #[test]
    fn backs_off_when_anilist_says_so() {
        assert_eq!(super::backoff(429, Some(46), Some(0), None, 0), Some(46));
        assert_eq!(super::backoff(429, None, None, None, 0), Some(60));
        assert_eq!(
            super::backoff(200, None, Some(2), Some(1_030), 1_000),
            Some(30)
        );
        assert_eq!(
            super::backoff(200, None, Some(2), Some(990), 1_000),
            Some(1)
        );
        assert_eq!(
            super::backoff(200, None, Some(50), Some(1_030), 1_000),
            None
        );
    }

    #[test]
    fn trailer_urls_keep_only_valid_known_sites() {
        let url = |site: Option<&str>, id: Option<&str>| {
            let t = super::Trailer {
                id: id.map(String::from),
                site: site.map(String::from),
            };
            t.url()
        };
        assert_eq!(
            url(Some("youtube"), Some("4MYo8FfiXMA")),
            Some("https://www.youtube.com/watch?v=4MYo8FfiXMA".into())
        );
        assert_eq!(
            url(Some("YouTube"), Some(" -_AbC123 ")),
            Some("https://www.youtube.com/watch?v=-_AbC123".into())
        );
        assert_eq!(
            url(Some("dailymotion"), Some("x8abcde")),
            Some("https://www.dailymotion.com/video/x8abcde".into())
        );
        for (site, id) in [
            (Some("vimeo"), Some("12345")),
            (Some("youtube"), Some("")),
            (Some("youtube"), Some("abc&t=1")),
            (Some("youtube"), Some("../bad")),
            (Some("youtube"), None),
            (None, Some("4MYo8FfiXMA")),
        ] {
            assert_eq!(url(site, id), None, "{site:?} {id:?}");
        }
    }
}
