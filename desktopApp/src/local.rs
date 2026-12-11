//! Melora's local catalogue adapter for the upstream UI and transport contracts.
use std::{collections::{BTreeMap, HashMap, HashSet}, path::PathBuf, sync::{Mutex, OnceLock}};
use serde::{Serialize, Deserialize};
use crate::{backend::*, model::{Card, Link, Shelf, ShelfKind, Target, Thumb, Track}, ytm};

#[derive(Default, Serialize, Deserialize)]
struct Playlist { id: String, name: String, entries: Vec<(String, String)> }
#[derive(Default, Serialize, Deserialize)]
struct Saved { folders: Vec<PathBuf>, liked: HashSet<String>, history: Vec<String>, playlists: Vec<Playlist>, name: String }
struct Catalog { saved: Saved, tracks: Vec<Track>, paths: HashMap<String, PathBuf> }
static CATALOG: OnceLock<Mutex<Catalog>> = OnceLock::new();
/// Local catalogue mode is the default desktop experience. The upstream online
/// implementation remains compiled for later opt-in, but local requests are served first.
pub fn is_local_first() -> bool { true }
fn key(prefix: &str, value: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("{prefix}{:x}", Sha256::digest(value.as_bytes()))
}
fn group_key(prefix:&str,value:&str)->String {
    let normalized=value.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    key(prefix,&normalized)
}
fn state() -> &'static Mutex<Catalog> {
    CATALOG.get_or_init(|| {
        let saved_path = crate::data_dir().join("local-library.json");
        let mut saved: Saved = std::fs::read(&saved_path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if saved.folders.is_empty() {
            let old = directories::ProjectDirs::from("com", "Melora", "Melora").unwrap().config_dir().join("library.json");
            if let Some(v) = std::fs::read(old).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) {
                saved.folders = serde_json::from_value(v["folders"].clone()).unwrap_or_default();
                saved.name = v["display_name"].as_str().unwrap_or("Melora").into();
                for p in v["liked"].as_array().into_iter().flatten().filter_map(|v|v.as_str()) { saved.liked.insert(key("local:",p)); }
                saved.history = v["recently_played"].as_array().into_iter().flatten().filter_map(|v|v.as_str()).map(|p|key("local:",p)).collect();
                for p in v["playlists"].as_array().into_iter().flatten() {
                    let name = p["name"].as_str().unwrap_or("Playlist");
                    saved.playlists.push(Playlist {id: uuid::Uuid::new_v4().to_string(), name:name.into(), entries:p["tracks"].as_array().into_iter().flatten().filter_map(|v|v.as_str()).map(|p|(uuid::Uuid::new_v4().to_string(), key("local:",p))).collect()});
                }
            }
        }
        let mut c = Catalog { saved, tracks:Vec::new(), paths:HashMap::new() }; c.scan(); c.save(); Mutex::new(c)
    })
}
impl Catalog {
    fn save(&self) { if let Ok(b)=serde_json::to_vec_pretty(&self.saved) { let _=std::fs::write(crate::data_dir().join("local-library.json"),b); } }
    fn scan(&mut self) {
        use lofty::prelude::*;
        self.tracks.clear(); self.paths.clear();
        for root in &self.saved.folders {
            for e in walkdir::WalkDir::new(root).into_iter().filter_map(Result::ok).filter(|e|e.file_type().is_file()) {
                let p=e.path(); let ext=p.extension().and_then(|s|s.to_str()).unwrap_or("").to_lowercase();
                if !matches!(ext.as_str(),"mp3"|"m4a"|"aac"|"flac"|"ogg"|"opus"|"wav"|"aiff"|"aif"|"alac"|"wma") {continue}
                let Ok(f)=lofty::probe::Probe::open(p).and_then(|p|p.read()) else {continue};
                let tag=f.primary_tag().or_else(||f.first_tag());
                let title=tag.and_then(|t|t.title()).map(|s|s.into_owned()).unwrap_or_else(||p.file_stem().unwrap_or_default().to_string_lossy().into_owned());
                let artist=tag.and_then(|t|t.artist()).map(|s|s.into_owned()).unwrap_or_else(||"Unknown artist".into());
                let album=tag.and_then(|t|t.album()).map(|s|s.into_owned()).unwrap_or_else(||crate::tr!("local-unknown-album").to_string());
                let id=key("local:",&p.to_string_lossy()); if self.paths.contains_key(&id) {continue}
                self.paths.insert(id.clone(),p.to_owned());
                self.tracks.push(Track{id:id.clone(), title:title.trim().into(), artists:vec![Link{name:artist.clone(),id:Some(group_key("artist:",&artist))}],album:Some(Link{name:album.clone(),id:Some(group_key("album:",&format!("{artist}\0{album}")))}),duration:Some(f.properties().duration().as_secs() as u32),thumbs:vec![Thumb{url:format!("song-cover://{id}"),width:1200,height:1200}],track_nr:tag.and_then(|t|t.track()).map(|n|n as u16),..Default::default()});
            }
        }
        self.tracks.sort_by(|a,b|a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        log::info!("Melora local catalogue: {} tracks",self.tracks.len());
    }
    fn tracks_for(&self,id:&str)->Vec<Track> {
        if id==ytm::LIBRARY_SONGS {return self.tracks.clone()}
        if id=="LM" {return self.tracks.iter().filter(|t|self.saved.liked.contains(&t.id)).cloned().collect()}
        if let Some(p)=self.saved.playlists.iter().find(|p|p.id==id) {return p.entries.iter().filter_map(|(_,id)|self.tracks.iter().find(|t|&t.id==id).cloned()).collect()}
        self.tracks.iter().filter(|t| t.album.as_ref().and_then(|a|a.id.as_deref())==Some(id) || t.artists.iter().any(|a|a.id.as_deref()==Some(id))).cloned().collect()
    }
    fn cards(&self, artists:bool)->Vec<Card> {
        let mut seen=BTreeMap::new();
        for t in &self.tracks { for l in if artists {t.artists.clone()} else {t.album.clone().into_iter().collect()} {if let Some(id)=l.id {let thumbs=if artists {vec![Thumb{url:format!("artist-cover://{id}"),width:1000,height:1000}]}else{t.thumbs.clone()};seen.entry(id.clone()).or_insert(Card{title:l.name, subtitle:if artists {String::new()} else {t.artist_line()},thumbs,target:if artists {Target::Artist(id)} else {Target::Album(id)},round:artists,links:if artists {vec![]} else {t.artists.clone()},album:None});}} }
        let mut cards:Vec<_>=seen.into_values().collect(); cards.sort_by_key(|c|c.title.to_lowercase()); cards
    }
    fn playlist_cards(&self)->Vec<Card> { self.saved.playlists.iter().map(|p|Card{title:p.name.clone(),subtitle:crate::tr!("local-song-count",count=p.entries.len()),thumbs:self.tracks_for(&p.id).first().map(|t|t.thumbs.clone()).unwrap_or_default(),target:Target::Playlist(p.id.clone()),round:false,links:vec![],album:None}).collect() }
    fn collection(&self,id:String)->Collection {
        let tracks=self.tracks_for(&id); let is_album=id.starts_with("album:");
        let title=if id=="LM" {crate::tr!("nav-liked-songs").to_string()} else if id==ytm::LIBRARY_SONGS {crate::tr!("nav-songs").to_string()} else if is_album {tracks.first().and_then(|t|t.album.as_ref()).map(|a|a.name.clone()).unwrap_or_default()} else {self.saved.playlists.iter().find(|p|p.id==id).map(|p|p.name.clone()).unwrap_or_else(||crate::tr!("nav-songs").to_string())};
        Collection{id:id.clone(),is_album,save_id:None,mix:None,title,subtitle:if is_album {tracks.first().map(Track::artist_line).unwrap_or_default()} else {crate::tr!("local-library").to_string()},artists:if is_album {tracks.first().map(|t|t.artists.clone()).unwrap_or_default()} else {vec![]},description:None,thumbs:tracks.first().map(|t|t.thumbs.clone()).unwrap_or_default(),count:Some(tracks.len() as u64),set_ids:self.saved.playlists.iter().find(|p|p.id==id).map(|p|p.entries.iter().map(|(s,_)|Some(s.clone())).collect()).unwrap_or_else(||vec![None;tracks.len()]),tracks,owned:!is_album && id!="LM" && id!=ytm::LIBRARY_SONGS,sorts:vec![]}
    }
}
fn shelf(title:&str,kind:ShelfKind)->Shelf {Shelf{title:title.into(),strapline:None,strap_thumb:None,own:false,kind}}
pub fn path(id:&str)->Option<PathBuf> {state().lock().unwrap().paths.get(id).cloned()}
pub fn duration(id:&str)->u64 {state().lock().unwrap().tracks.iter().find(|t|t.id==id).and_then(|t|t.duration).unwrap_or(0) as u64*1000}
pub fn all()->Vec<Track> {state().lock().unwrap().tracks.clone()}
pub fn track_count()->usize {state().lock().unwrap().tracks.len()}
pub fn home_day()->u64 {std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()/86_400}
fn usable_image(bytes: Vec<u8>) -> Option<Vec<u8>> {
    image::load_from_memory(&bytes).ok().map(|_| bytes)
}

fn sidecar_cover(dir: &std::path::Path) -> Option<Vec<u8>> {
    let names = ["cover", "folder", "front", "album", "artwork", "albumart"];
    let extensions = ["jpg", "jpeg", "png", "webp"];
    for name in names {
        for ext in extensions {
            let file = dir.join(format!("{name}.{ext}"));
            if let Ok(meta) = std::fs::metadata(&file)
                && meta.is_file() && meta.len() <= 25 * 1024 * 1024
                && let Ok(bytes) = std::fs::read(file)
                && let Some(bytes) = usable_image(bytes)
            {
                return Some(bytes);
            }
        }
    }
    // Windows music folders commonly use capitalized names or a space in "Front Cover".
    let Ok(entries) = std::fs::read_dir(dir) else { return None };
    for entry in entries.flatten() {
        let path = entry.path();
        let stem: String = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default()
            .to_ascii_lowercase().chars().filter(|c| !matches!(c, ' ' | '_' | '-')).collect();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or_default().to_ascii_lowercase();
        if !matches!(stem.as_str(), "cover" | "folder" | "front" | "frontcover" | "album" | "artwork" | "albumart")
            || !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp") { continue; }
        if let Ok(meta) = entry.metadata()
            && meta.is_file() && meta.len() <= 25 * 1024 * 1024
            && let Ok(bytes) = std::fs::read(path)
            && let Some(bytes) = usable_image(bytes)
        {
            return Some(bytes);
        }
    }
    None
}

pub fn cover(id:&str)->Option<Vec<u8>> {
    use lofty::prelude::*;
    let p=path(id)?;
    if let Ok(tagged) = lofty::probe::Probe::open(&p).and_then(|probe| probe.read()) {
        let embedded = tagged.primary_tag().or_else(||tagged.first_tag()).and_then(|tag| {
            tag.pictures().iter().find(|picture| picture.pic_type() == lofty::picture::PictureType::CoverFront)
                .or_else(|| tag.pictures().first())
        }).and_then(|picture| usable_image(picture.data().to_vec()));
        if embedded.is_some() {
            log::debug!("local artwork {}: embedded image", id);
            return embedded;
        }
    }
    if let Some(bytes) = sidecar_cover(p.parent()?) {
        log::debug!("local artwork {}: folder sidecar image", id);
        return Some(bytes);
    }
    let cache=crate::data_dir().join("apple-covers"); let _=std::fs::create_dir_all(&cache); let file=cache.join(id.replace(':',"_"));
    if let Ok(b)=std::fs::read(&file){if image::load_from_memory(&b).is_ok(){log::debug!("local artwork {}: cached Apple album image", id);return Some(b)}}
    let track=state().lock().unwrap().tracks.iter().find(|t|t.id==id).cloned()?;
    let client=reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(8)).build().ok()?;
    let result=(|| {let v:serde_json::Value=client.get("https://itunes.apple.com/search").query(&[("term",format!("{} {}",track.artist_line(),track.album.as_ref()?.name)),("entity","album".into()),("limit","5".into())]).send().ok()?.json().ok()?;
        let wanted=track.artist_line().to_lowercase(); let hit=v["results"].as_array()?.iter().find(|v|v["artistName"].as_str().is_some_and(|a|a.to_lowercase()==wanted))?;
        let url=hit["artworkUrl100"].as_str()?.replace("100x100bb","1200x1200bb");client.get(url).send().ok()?.bytes().ok().map(|b|b.to_vec())})();
    if let Some(bytes)=result.as_ref(){let _=std::fs::write(file,bytes);}
    if result.is_some() { log::debug!("local artwork {}: Apple album lookup", id); }
    else { log::debug!("local artwork {}: no embedded, folder, or Apple artwork found", id); }
    result
}
fn spotify_artist_cover(name:&str,titles:&[String])->Option<Vec<u8>> {
    let dir=crate::data_dir();
    let cookie=crate::vault::get("spotify sp_dc",&dir)?;
    let cookie=String::from_utf8(cookie).ok()?;
    let runtime=tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
    runtime.block_on(crate::transfer::spotify::artist_image(&cookie,name,titles,&dir))
}
pub(crate) fn title_key(value:&str)->Option<String> {
    let base=value.split(" (").next().unwrap_or(value).split(" [").next().unwrap_or(value);
    let base=base.strip_suffix(" - Single").or_else(||base.strip_suffix(" - EP")).unwrap_or(base);
    let key=match_key(base)?;
    let japanese=base.chars().any(|c|matches!(c,'\u{3040}'..='\u{30ff}'|'\u{3400}'..='\u{9fff}'));
    (key.chars().count()>=if japanese{2}else{4}).then_some(key)
}
/// Looks up a performer photo through Deezer's public artist search endpoint and caches it
/// locally. This is called by the image loader's blocking worker, never during UI layout.
pub fn artist_cover(id:&str)->Option<Vec<u8>> {
    let (name, cache_key, albums, local_titles) = {
        let c=state().lock().unwrap();
        let track=c.tracks.iter().find(|t|t.artists.iter().any(|a|a.id.as_deref()==Some(id)))?;
        let name=track.artists.iter().find(|a|a.id.as_deref()==Some(id))?.name.clone();
        let mut albums:HashMap<String,(usize,Vec<String>)>=HashMap::new();
        for t in c.tracks.iter().filter(|t|t.artists.iter().any(|a|a.id.as_deref()==Some(id))) {
            let album_id=t.album.as_ref().and_then(|a|a.id.clone()).unwrap_or_else(||t.id.clone());
            let entry=albums.entry(album_id).or_insert_with(||(0,Vec::new()));
            entry.0+=1;
            entry.1.push(t.id.clone());
        }
        let mut albums:Vec<_>=albums.into_values().collect();
        albums.sort_by_key(|(count,_)|std::cmp::Reverse(*count));
        let local_titles=c.tracks.iter().filter(|t|t.artists.iter().any(|a|a.id.as_deref()==Some(id))).map(|t|t.title.clone()).collect::<Vec<_>>();
        // v4 invalidates portraits cached before the mobile catalogue matching
        // and local-album-first fallback were applied.
        (name, key("artist-cache-v4:",id), albums, local_titles)
    };
    let cache=crate::data_dir().join("artist-covers");
    let _=std::fs::create_dir_all(&cache);
    // Artist IDs carry a `artist:` prefix; a colon is an NTFS alternate-stream marker,
    // so sanitize it before using the cache key as a Windows filename.
    let file=cache.join(cache_key.replace(':', "_"));
    if let Ok(bytes)=std::fs::read(&file) { if !bytes.is_empty(){return Some(bytes)} }
    let client=reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(8)).user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0 Safari/537.36").build().ok()?;
    // Match the mobile catalogue proof: accents, punctuation and case do not
    // distinguish names, while artist identity requires an actual shared song
    // or release title in Apple's lookup response (not a loose search hit).
    let local_title_keys:HashSet<_>=local_titles.iter().filter_map(|title|title_key(title)).collect();
    // Prefer artwork already attached to the user's local albums before any
    // third-party artist-photo provider.
    let local_album_art=||->Option<Vec<u8>> {
        albums.iter().flat_map(|(_,ids)|ids).find_map(|track_id|cover(track_id))
    };
    // The precedence mirrors mobile: verified Apple Music photo, Spotify photo
    // only with an existing session, local art before the last-resort Deezer.
    let result=apple_artist_cover(&client,&name,&local_title_keys).map(|b|(b,"Apple Music artist artwork"))
        .or_else(||spotify_artist_cover(&name,&local_titles).map(|b|(b,"verified Spotify artist photo")))
        .or_else(||local_album_art().map(|b|(b,"local album artwork")))
        .or_else(||deezer_artist_cover(&client,&name,&local_title_keys).map(|b|(b,"verified Deezer artist artwork")));
    // Keep the local album fallback even when a provider request fails, and
    // finally use the track's ordinary artwork path (embedded or Apple album).
    let result=result.or_else(||local_album_art().map(|bytes|(bytes,"local album artwork")))
        .or_else(||albums.iter().flat_map(|(_,ids)|ids).find_map(|track_id|cover(track_id).map(|bytes|(bytes,"track artwork fallback"))));
    match result {
        Some((bytes,source))=>{let _=std::fs::write(file,&bytes);log::info!("artist artwork fetched and cached ({source}): {name}");Some(bytes)}
        None=>{log::debug!("artist artwork and album-cover fallback unavailable: {name}");None}
    }
}
fn apple_artist_cover(client:&reqwest::blocking::Client,name:&str,local_titles:&HashSet<String>)->Option<Vec<u8>> {
    let apple:serde_json::Value=client.get("https://itunes.apple.com/search").query(&[("term",name),("entity","musicArtist"),("limit","5"),("country","US")]).send().ok()?.error_for_status().ok()?.json().ok()?;
    let artists=apple["results"].as_array()?;
    let artist_key=match_key(name)?;
    for candidate in artists.iter().filter(|a|a["artistName"].as_str().and_then(match_key).as_deref()==Some(artist_key.as_str())) {
        let Some(artist_id)=candidate["artistId"].as_u64() else {continue};
        let catalogue:serde_json::Value=match client.get("https://itunes.apple.com/lookup").query(&[("id",artist_id.to_string()),("entity","song".to_owned()),("limit","200".to_owned())]).send().and_then(reqwest::blocking::Response::error_for_status).and_then(|r|r.json()) {Ok(v)=>v,Err(_)=>continue};
        let verified=catalogue["results"].as_array().is_some_and(|rows|rows.iter().any(|row| {
            [row["trackName"].as_str(),row["collectionName"].as_str()].into_iter().flatten()
                .filter_map(title_key).any(|title|local_titles.contains(&title))
        }));
        if !verified {continue;}
        let page=candidate["artistLinkUrl"].as_str().map(|s|s.split('?').next().unwrap_or(s).to_owned())
            .filter(|s|s.starts_with("https://music.apple.com/"))
            .unwrap_or_else(||format!("https://music.apple.com/us/artist/{artist_id}"));
        let html=client.get(page).send().ok()?.error_for_status().ok()?.text().ok()?;
        let marker=html.find("id=\"serialized-server-data\"")?;
        let rest=&html[marker..];let start=rest.find('>')?+1;let end=rest[start..].find("</script>")?;
        let parsed:serde_json::Value=serde_json::from_str(&rest[start..start+end]).ok()?;
        fn find_header(v:&serde_json::Value)->Option<&serde_json::Value>{match v {serde_json::Value::Object(o)=>{if o.contains_key("artistLogo"){return Some(v)} o.values().find_map(find_header)},serde_json::Value::Array(a)=>a.iter().find_map(find_header),_=>None}}
        let header=find_header(&parsed)?;
        let art=header.get("artwork").or_else(||header.get("colorBackdropArtwork")).and_then(|a|a.get("dictionary")).and_then(|d|d.get("url")).and_then(serde_json::Value::as_str)?;
        if !art.contains("{w}"){continue;}
        let url=art.replace("{w}","1200").replace("{h}","1200").replace("{c}","bb").replace("{f}","jpg");
        let bytes=client.get(url).send().ok()?.error_for_status().ok()?.bytes().ok()?.to_vec();
        if !bytes.is_empty(){return Some(bytes)}
    }
    None
}
fn deezer_artist_cover(client:&reqwest::blocking::Client,name:&str,local_titles:&HashSet<String>)->Option<Vec<u8>> {
    let response:serde_json::Value=client.get("https://api.deezer.com/search/artist").query(&[("q",name),("limit","8")]).send().ok()?.error_for_status().ok()?.json().ok()?;
    let wanted=match_key(name)?;
    let found=response["data"].as_array()?.iter().find(|a|a["name"].as_str().and_then(match_key).as_deref()==Some(wanted.as_str()))?;
    let artist_id=found["id"].as_u64()?;
    let top:serde_json::Value=client.get(format!("https://api.deezer.com/artist/{artist_id}/top")).query(&[("limit","50")]).send().ok()?.error_for_status().ok()?.json().ok()?;
    let tracks=top["data"].as_array()?;
    let matched=|t:&serde_json::Value|title_key(t["title"].as_str().unwrap_or_default()).is_some_and(|title|local_titles.contains(&title));
    if !tracks.iter().any(|t|matched(t)){return None;}
    let download=|url:&str|->Option<Vec<u8>>{let bytes=client.get(url).send().ok()?.error_for_status().ok()?.bytes().ok()?.to_vec();(!bytes.is_empty()).then_some(bytes)};
    if let Some(url)=found["picture_xl"].as_str().or_else(||found["picture_big"].as_str())
        && let Some(bytes)=download(url){return Some(bytes)}
    let best=tracks.iter().filter(|t|matched(t)).max_by_key(|t|t["rank"].as_u64().unwrap_or(0))?;
    download(best["album"]["cover_xl"].as_str().or_else(||best["album"]["cover_big"].as_str())?)
}
/// Artwork-themed, blurred cover for the artist hero. Runs only in the image loader worker.
pub fn artist_backdrop(id:&str)->Option<Vec<u8>> {
    let path=crate::data_dir().join("artist-covers").join(format!("backdrop_{}",key("artist-cache-v4:",id).replace(':',"_")));
    if let Ok(bytes)=std::fs::read(&path) {if !bytes.is_empty(){return Some(bytes)}}
    let source=artist_cover(id)?;
    let image=image::load_from_memory(&source).ok()?.resize_to_fill(1500,520,image::imageops::FilterType::Lanczos3).blur(26.0);
    let mut bytes=std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes,image::ImageFormat::Jpeg).ok()?;
    let result=bytes.into_inner();let _=std::fs::write(path,&result);Some(result)
}
pub fn folders()->Vec<PathBuf>{state().lock().unwrap().saved.folders.clone()}
pub fn add_folder(p:PathBuf){let mut c=state().lock().unwrap();if !c.saved.folders.contains(&p){c.saved.folders.push(p)} c.scan();c.save();}
pub fn dispatch(req:Req)->Result<Option<Resp>,Req>{
    // Only these requests reach the upstream metadata and local audio paths.
    if matches!(&req,Req::Play{..}|Req::Prefetch{..}|Req::StageNext{..}|Req::GaplessStarted{..}|Req::Lyrics(_)|Req::Art{..}|Req::Canvas(_)|Req::LyricsExtras{..}) {
        if let Req::Play{video_id,..}=&req {let mut c=state().lock().unwrap();c.saved.history.retain(|id|id!=video_id);c.saved.history.insert(0,video_id.clone());c.saved.history.truncate(500);c.save();}
        return Err(req)
    }
    let mut c=state().lock().unwrap();
    let resp=match req {
        Req::Home(_)|Req::HomeMore(_)=> {let albums=daily_cards(c.cards(false),"albums");let artists=daily_cards(c.cards(true),"artists");Resp::Home(ytm::HomePage{chips:vec![],continuation:None,shelves:vec![shelf("Listen again",ShelfKind::Songs{tracks:c.saved.history.iter().filter_map(|id|c.tracks.iter().find(|t|&t.id==id).cloned()).take(12).collect(),rows:3}),shelf("Quick picks",ShelfKind::Songs{tracks:c.tracks.iter().take(24).cloned().collect(),rows:4}),shelf("Album of the Day",ShelfKind::Cards(albums)),shelf("Artist of the Day",ShelfKind::Cards(artists)),shelf("Albums",ShelfKind::Cards(c.cards(false))),shelf("Artists",ShelfKind::Cards(c.cards(true))),shelf("Your playlists",ShelfKind::Cards(c.playlist_cards()))]})},
        Req::Explore(_)=>Resp::Explore(Explore{new_albums:c.cards(false),charts:c.playlist_cards(),top:c.tracks.iter().take(30).cloned().collect(),moods:vec![]}),
        Req::Library=>Resp::Library(Library{playlists:c.playlist_cards(),albums:c.cards(false),artists:c.cards(true),podcasts:vec![],playlists_failed:false,albums_failed:false,artists_failed:false}),
        Req::History=>Resp::History(c.saved.history.iter().filter_map(|id|c.tracks.iter().find(|t|&t.id==id).cloned()).collect()),
        Req::Uploads=>Resp::Uploads(c.tracks.clone()),
        Req::Upload(files)=>{let done=files.len();for path in files {if !c.saved.folders.contains(&path){c.saved.folders.push(path)}}c.scan();c.save();Resp::Uploaded{done,failed:vec![]}},
        Req::Account=>Resp::Account{name:Some(if c.saved.name.is_empty(){"Melora".into()}else{c.saved.name.clone()}),photo:None},
        Req::Album{id,load}|Req::Playlist{id,load,..}=>Resp::Collection{load,c:c.collection(id),more:false},
        Req::Artist(id)=>{let tracks=c.tracks_for(&id);let name=tracks.first().map(Track::artist_line).unwrap_or_default();let banner=vec![Thumb{url:format!("artist-cover://{id}"),width:1000,height:1000}];Resp::Artist(ArtistPage{id:id.clone(),name,banner,subscribers:None,subscribed:false,channel_id:None,mix:None,asked:std::time::Instant::now(),description:None,top:tracks.clone(),top_playlist:None,releases:vec![ArtistReleaseShelf{title:"Albums".into(),cards:c.cards(false).into_iter().filter(|a|a.links.iter().any(|l|l.id.as_deref()==Some(&id))).collect(),load:ArtistReleaseLoad::Exhausted}],videos:vec![],library:vec![],playlists:vec![],similar:vec![]})},
        Req::Search(query)|Req::SearchSignedOut(query)|Req::SearchIn{query,..}=>{let q=query.to_lowercase();let matches=|s:&str|s.to_lowercase().contains(&q);Resp::Search(SearchResults{query,scope:ytm::Scope::Everywhere,tracks:c.tracks.iter().filter(|t|matches(&format!("{} {} {}",t.title,t.artist_line(),t.album.as_ref().map(|a|a.name.as_str()).unwrap_or("")))).cloned().collect(),tracks_more:None,tracks_more_loading:false,videos:vec![],videos_more:None,videos_more_loading:false,albums:c.cards(false).into_iter().filter(|a|matches(&a.title)).collect(),artists:c.cards(true).into_iter().filter(|a|matches(&a.title)).collect(),playlists:c.playlist_cards().into_iter().filter(|a|matches(&a.title)).collect(),community:vec![],podcasts:vec![],episodes:vec![]})},
        Req::Suggest{query,round}=>Resp::Suggest{query,round,terms:vec![],hits:vec![]},
        Req::Like{video_id,like}=>{if like{c.saved.liked.insert(video_id.clone());}else{c.saved.liked.remove(&video_id);}c.save();Resp::Liked{video_id,like,other:None}},
        Req::SongRating{video_id,round}=>Resp::SongRating{rating:Some(if c.saved.liked.contains(&video_id){ytm::SongRating::Like}else{ytm::SongRating::Indifferent}),video_id,round},
        Req::LikeMany{video_ids,like,..}=>{for id in &video_ids {if like{c.saved.liked.insert(id.clone());}else{c.saved.liked.remove(id);}}c.save();Resp::LikedMany{video_ids,failed:vec![],like,others:vec![]}},
        Req::CreatePlaylist{title,video_ids}=>{let id=uuid::Uuid::new_v4().to_string();let songs=video_ids.len();c.saved.playlists.push(Playlist{id:id.clone(),name:title,entries:video_ids.into_iter().map(|id|(uuid::Uuid::new_v4().to_string(),id)).collect()});c.save();Resp::PlaylistCreated{id,songs}},
        Req::EditPlaylist{id,title,..}=>{if let Some(p)=c.saved.playlists.iter_mut().find(|p|p.id==id){p.name=title}c.save();Resp::PlaylistChanged{id,change:PlaylistChange::Updated}},
        Req::AddToPlaylist{playlist_id,tracks,..}=>{let ids:Vec<_>=tracks.iter().map(|t|t.id.clone()).collect();if let Some(p)=c.saved.playlists.iter_mut().find(|p|p.id==playlist_id){p.entries.extend(ids.iter().map(|id|(uuid::Uuid::new_v4().to_string(),id.clone())));}c.save();Resp::AddedToPlaylist{id:playlist_id,video_ids:ids,error:None}},
        Req::PlaylistsWith(video_id)=>Resp::PlaylistsWith{ids:Some(c.saved.playlists.iter().filter(|p|p.entries.iter().any(|(_,id)|id==&video_id)).map(|p|p.id.clone()).collect()),video_id},
        Req::DeletePlaylist(id)=>{c.saved.playlists.retain(|p|p.id!=id);c.save();return Ok(None)},
        Req::RemoveFromPlaylist{playlist_id,items}=>{if let Some(p)=c.saved.playlists.iter_mut().find(|p|p.id==playlist_id){p.entries.retain(|(entry,id)|!items.iter().any(|(vid,set)|entry==set || (set.is_empty()&&id==vid)));}c.save();return Ok(None)},
        Req::MoveInPlaylist{playlist_id,move_id,set_id,before}=>{if let Some(p)=c.saved.playlists.iter_mut().find(|p|p.id==playlist_id){if let Some(from)=p.entries.iter().position(|(e,_)|e==&set_id){let e=p.entries.remove(from);let to=before.as_ref().and_then(|b|p.entries.iter().position(|(e,_)|e==b)).unwrap_or(p.entries.len());p.entries.insert(to,e);}}c.save();Resp::PlaylistMoved{id:playlist_id,move_id,ok:true}},
        Req::PlayCollection{target}=>{let id=match &target{Target::Album(id)|Target::Playlist(id)|Target::Artist(id)=>id.clone(),Target::Song(t)=>t.id.clone()};let col=c.collection(id);Resp::PlayQueue{target,title:col.title,tracks:col.tracks}},
        Req::Radio{seed,smart,ask,..}=>Resp::Radio{seed,smart,ask,tracks:c.tracks.iter().take(30).cloned().collect()},
        Req::Related{generation,epoch,..}=>Resp::Related{generation,epoch,shelves:Some(vec![shelf("From your library",ShelfKind::Cards(c.cards(false)))])},
        Req::Reachable=>Resp::Reachable(true),
        _=>return Ok(None),
    };Ok(Some(resp))
}
fn daily_cards(mut cards:Vec<Card>,category:&str)->Vec<Card>{
    use sha2::{Digest,Sha256};
    let day=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()/86_400;
    cards.sort_by_key(|c|Sha256::digest(format!("{category}:{day}:{}",c.title).as_bytes()).to_vec());
    let count=if category=="albums" {8} else {5+(day%3) as usize};
    cards.truncate(count);cards
}
pub(crate) fn match_key(value:&str)->Option<String>{
    use unicode_normalization::UnicodeNormalization;
    let compat=value.nfkc().collect::<String>().to_lowercase().replace('$',"s");
    let key=compat.nfd().filter(|c|c.is_alphanumeric()).collect::<String>();
    (!key.is_empty()).then_some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_sidecar_artwork_is_found_case_insensitively() {
        let dir = std::env::temp_dir().join(format!("melora-artwork-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Front Cover.PNG");
        image::RgbaImage::from_pixel(3, 3, image::Rgba([220, 20, 50, 255]))
            .save_with_format(&path, image::ImageFormat::Png).unwrap();

        let bytes = sidecar_cover(&dir).expect("folder artwork should be used when tags have no art");
        let image = image::load_from_memory(&bytes).unwrap();
        assert_eq!((image.width(), image.height()), (3, 3));
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn catalogue() -> Catalog {
        let song=Track{id:"local:test".into(),title:"Lemon".into(),artists:vec![Link{name:"Kenshi Yonezu".into(),id:Some("artist:kenshi".into())}],album:Some(Link{name:"Lemon".into(),id:Some("album:lemon".into())}),..Default::default()};
        Catalog{saved:Saved{playlists:vec![Playlist{id:"p".into(),name:"Duplicates".into(),entries:vec![("first".into(),song.id.clone()),("second".into(),song.id.clone())]}],..Default::default()},tracks:vec![song],paths:HashMap::new()}
    }
    #[test]
    fn duplicate_playlist_songs_keep_distinct_stable_entry_ids() {
        let c=catalogue(); let list=c.collection("p".into());
        assert_eq!(list.tracks.len(),2);assert_eq!(list.set_ids,vec![Some("first".into()),Some("second".into())]);
        let bytes=serde_json::to_vec(&c.saved).unwrap();let restored:Saved=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(restored.playlists[0].entries,c.saved.playlists[0].entries);
    }
    #[test]
    fn album_and_artist_cards_open_the_same_local_tracks() {
        let c=catalogue();assert_eq!(c.tracks_for("album:lemon"),c.tracks_for("artist:kenshi"));
        assert!(matches!(&c.cards(false)[0].target,Target::Album(id) if id=="album:lemon"));
        assert!(matches!(&c.cards(true)[0].target,Target::Artist(id) if id=="artist:kenshi"));
    }
}
