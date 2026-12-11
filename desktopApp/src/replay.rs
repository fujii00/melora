//! Local listening totals for Replay.
//!
//! Samples wall-clock time only while a track is playing. Like the mobile
//! recorder, it stores small per-track and per-day aggregates rather than an
//! unbounded event log. Nothing in this file is uploaded.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::model::{Thumb, Track};

const MAX_STEP: Duration = Duration::from_secs(8);
const FLUSH_AFTER: Duration = Duration::from_secs(5);
const PLAY_FLOOR_MS: u64 = 30_000;
const PLAY_CEILING_MS: u64 = 4 * 60 * 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    Weekly,
    Monthly,
    Yearly,
    #[default]
    Lifetime,
}

#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub total_ms: u64,
    pub total_plays: u64,
    pub songs: Vec<TrackRow>,
    pub artists: Vec<NameRow>,
    pub albums: Vec<NameRow>,
    pub peak_hour: Option<u8>,
    pub busiest_day: Option<(String, u64)>,
}

#[derive(Clone, Debug)]
pub struct TrackRow {
    pub track: Track,
    pub ms: u64,
    pub plays: u64,
}

#[derive(Clone, Debug)]
pub struct NameRow {
    pub title: String,
    pub subtitle: String,
    pub id: Option<String>,
    pub thumbs: Vec<Thumb>,
    pub ms: u64,
    pub plays: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct Data {
    #[serde(default)]
    version: u8,
    #[serde(default)]
    tracks: HashMap<String, Entry>,
    /// Local date → milliseconds per local hour (0 through 23).
    #[serde(default)]
    hours: HashMap<String, Vec<u64>>,
}

#[derive(Default, Serialize, Deserialize)]
struct Entry {
    track: Track,
    ms: u64,
    plays: u64,
    days: HashMap<String, Day>,
}

#[derive(Default, Serialize, Deserialize)]
struct Day {
    ms: u64,
    plays: u64,
}

struct Active {
    id: String,
    generation: u64,
    last: Instant,
    played_ms: u64,
    counted: bool,
}

pub struct Recorder {
    path: PathBuf,
    data: Data,
    active: Option<Active>,
    dirty: bool,
    last_flush: Instant,
    revision: u64,
    cached: Option<(Period, u64, Instant, Summary)>,
}

impl Recorder {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join("replay.json");
        let data = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            data,
            active: None,
            dirty: false,
            last_flush: Instant::now(),
            revision: 0,
            cached: None,
        }
    }

    /// One player tick. Track changes, pauses, resumes and seeks never turn
    /// time away from the speakers into listening time.
    pub fn sample(&mut self, track: Option<&Track>, playing: bool, generation: u64, duration_ms: u64) {
        let Some(track) = track.filter(|_| playing) else {
            self.active = None;
            self.flush();
            return;
        };
        let now = Instant::now();
        let changed = self.active.as_ref().is_none_or(|a| a.id != track.id || a.generation != generation);
        if changed {
            self.active = Some(Active {
                id: track.id.clone(),
                generation,
                last: now,
                played_ms: 0,
                counted: false,
            });
            return;
        }

        let Some(active) = self.active.as_mut() else { return };
        let step = now.saturating_duration_since(active.last).min(MAX_STEP).as_millis() as u64;
        active.last = now;
        if step == 0 {
            self.flush_if_due();
            return;
        }
        active.played_ms = active.played_ms.saturating_add(step);
        let threshold = if duration_ms > 0 {
            (duration_ms / 2).min(PLAY_CEILING_MS).max(PLAY_FLOOR_MS)
        } else {
            PLAY_FLOOR_MS
        };
        let count_play = !active.counted && active.played_ms >= threshold;
        if count_play {
            active.counted = true;
        }

        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let (date, hour) = local_date_hour(now_secs);
        let entry = self.data.tracks.entry(track.id.clone()).or_default();
        if entry.track != *track {
            entry.track = track.clone();
        }
        entry.ms = entry.ms.saturating_add(step);
        if count_play {
            entry.plays = entry.plays.saturating_add(1);
        }
        let day = entry.days.entry(date.clone()).or_default();
        day.ms = day.ms.saturating_add(step);
        if count_play {
            day.plays = day.plays.saturating_add(1);
        }
        let hours = self.data.hours.entry(date).or_insert_with(|| vec![0; 24]);
        if hours.len() < 24 {
            hours.resize(24, 0);
        }
        hours[hour as usize] = hours[hour as usize].saturating_add(step);
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
        self.cached = None;
        self.flush_if_due();
    }

    pub fn summary(&mut self, period: Period) -> Summary {
        let today_secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let (today, _) = local_date_hour(today_secs);
        if let Some((cached_period, revision, at, summary)) = &self.cached
            && *cached_period == period
            && *revision == self.revision
            && at.elapsed() < Duration::from_secs(1)
        {
            return summary.clone();
        }
        let range = date_range(period, &today);
        let mut summary = Summary::default();
        let mut day_totals: HashMap<String, u64> = HashMap::new();
        let mut hour_totals = [0u64; 24];
        let mut artists: HashMap<String, NameRow> = HashMap::new();
        let mut albums: HashMap<String, NameRow> = HashMap::new();

        for (id, entry) in &self.data.tracks {
            let (ms, plays) = totals_in(&entry.days, range.as_ref());
            if ms == 0 { continue; }
            summary.total_ms = summary.total_ms.saturating_add(ms);
            summary.total_plays = summary.total_plays.saturating_add(plays);
            summary.songs.push(TrackRow { track: entry.track.clone(), ms, plays });
            for (date, day) in &entry.days {
                if in_range(date, range.as_ref()) {
                    *day_totals.entry(date.clone()).or_default() += day.ms;
                }
            }

            if let Some(artist) = entry.track.artists.first() {
                let key = crate::local::match_key(&artist.name).unwrap_or_else(|| artist.name.to_lowercase());
                let thumbs = artist.id.as_deref()
                    .filter(|_| crate::local::is_local_first())
                    .map(|id| vec![Thumb { url: format!("artist-cover://{id}"), width: 1000, height: 1000 }])
                    .unwrap_or_else(|| entry.track.thumbs.clone());
                let row = artists.entry(key).or_insert_with(|| NameRow {
                    title: artist.name.clone(),
                    subtitle: String::new(),
                    id: artist.id.clone(),
                    thumbs: thumbs.clone(),
                    ms: 0,
                    plays: 0,
                });
                add_name(row, ms, plays, entry.track.first_artist_id(), &thumbs);
            }
            if let Some(album) = entry.track.album.as_ref().filter(|a| !a.name.trim().is_empty()) {
                let artist = entry.track.artist_line();
                let key = format!("{}\u{1f}{}", crate::local::match_key(&album.name).unwrap_or_else(|| album.name.to_lowercase()), crate::local::match_key(&artist).unwrap_or_else(|| artist.to_lowercase()));
                let row = albums.entry(key).or_insert_with(|| NameRow {
                    title: album.name.clone(),
                    subtitle: artist.clone(),
                    id: album.id.clone(),
                    thumbs: entry.track.thumbs.clone(),
                    ms: 0,
                    plays: 0,
                });
                add_name(row, ms, plays, album.id.as_deref(), &entry.track.thumbs);
            }
            let _ = id;
        }

        for (date, hours) in &self.data.hours {
            if !in_range(date, range.as_ref()) { continue; }
            for (index, value) in hours.iter().take(24).enumerate() {
                hour_totals[index] = hour_totals[index].saturating_add(*value);
            }
        }
        summary.peak_hour = hour_totals.iter().enumerate().max_by_key(|(_, ms)| **ms).filter(|(_, ms)| **ms > 0).map(|(hour, _)| hour as u8);
        summary.busiest_day = day_totals.into_iter().max_by_key(|(_, ms)| *ms);
        summary.songs.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| b.plays.cmp(&a.plays)));
        summary.artists = artists.into_values().collect();
        summary.albums = albums.into_values().collect();
        summary.artists.sort_by(|a,b| b.ms.cmp(&a.ms).then_with(|| b.plays.cmp(&a.plays)));
        summary.albums.sort_by(|a,b| b.ms.cmp(&a.ms).then_with(|| b.plays.cmp(&a.plays)));
        self.cached = Some((period, self.revision, Instant::now(), summary.clone()));
        summary
    }

    /// Replay stories are available in December, once there is local listening to show.
    pub fn year_story_summary(&mut self) -> Option<(i32, Summary)> {
        let today_secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let (today, _) = local_date_hour(today_secs);
        let (year, month, _) = parse_date(&today)?;
        if month != 12 {
            return None;
        }
        let summary = self.summary(Period::Yearly);
        (!summary.songs.is_empty()).then_some((year as i32, summary))
    }

    pub fn flush(&mut self) {
        if !self.dirty { return; }
        let Some(parent) = self.path.parent() else { return };
        if std::fs::create_dir_all(parent).is_err() { return; }
        let temporary = self.path.with_extension("json.tmp");
        let Ok(bytes) = serde_json::to_vec(&self.data) else { return };
        if std::fs::write(&temporary, bytes).is_ok() {
            if std::fs::rename(&temporary, &self.path).is_err() {
                let _ = std::fs::remove_file(&self.path);
                let _ = std::fs::rename(&temporary, &self.path);
            }
            self.dirty = false;
            self.last_flush = Instant::now();
        }
    }

    fn flush_if_due(&mut self) {
        if self.dirty && self.last_flush.elapsed() >= FLUSH_AFTER { self.flush(); }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) { self.flush(); }
}

fn add_name(row: &mut NameRow, ms: u64, plays: u64, id: Option<&str>, thumbs: &[Thumb]) {
    row.ms = row.ms.saturating_add(ms);
    row.plays = row.plays.saturating_add(plays);
    if row.id.is_none() { row.id = id.map(str::to_owned); }
    if row.thumbs.is_empty() { row.thumbs = thumbs.to_vec(); }
}

fn totals_in(days: &HashMap<String, Day>, range: Option<&(String, String)>) -> (u64, u64) {
    days.iter().filter(|(date, _)| in_range(date, range)).fold((0, 0), |(ms, plays), (_, day)| {
        (ms.saturating_add(day.ms), plays.saturating_add(day.plays))
    })
}

fn in_range(date: &str, range: Option<&(String, String)>) -> bool {
    range.is_none_or(|(start, end)| date >= start.as_str() && date <= end.as_str())
}

fn date_range(period: Period, today: &str) -> Option<(String, String)> {
    match period {
        Period::Lifetime => None,
        Period::Weekly => {
            let (year, month, day) = parse_date(today)?;
            let days = days_from_civil(year, month, day);
            let monday_offset = (days + 3).rem_euclid(7);
            Some((date_from_days(days - monday_offset), today.to_owned()))
        }
        Period::Monthly => Some((format!("{}-01", &today[..7]), format!("{}-31", &today[..7]))),
        Period::Yearly => Some((format!("{}-01-01", &today[..4]), format!("{}-12-31", &today[..4]))),
    }
}

fn local_date_hour(unix_seconds: u64) -> (String, u8) {
    let offset = crate::ytmapi::utc_offset_minutes() as i64 * 60;
    let local = (unix_seconds as i64).saturating_add(offset);
    let days = local.div_euclid(86_400);
    let hour = (local.rem_euclid(86_400) / 3_600) as u8;
    (date_from_days(days), hour)
}

fn date_from_days(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn parse_date(date: &str) -> Option<(i64, u32, u32)> {
    let mut parts = date.split('-');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

// Howard Hinnant's civil calendar conversion; day zero is 1970-01-01.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let doy = (153 * (month as i64 + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year, month as u32, day as u32)
}
