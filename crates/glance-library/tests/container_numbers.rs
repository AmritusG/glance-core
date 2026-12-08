//! MaCrate 0.18.2: the length, rate and size of Matroska / WebM, AVI and MXF clips from their headers (DXVKit Plus's
//! `container_video`), stored by the indexer, and a clip's header read once: a content today's readers read is never
//! read again — a file that states no length included (Swift retries a NULL duration on every pass). A library 0.18.1
//! left is read once more where 0.18.2 adds something (its rows' length, rate, size; a FourCC label that now has a
//! name), then settles.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing, clippy::float_cmp)]

use glance_library::header::extract_info;
use glance_library::indexer::{Indexer, IndexerEvent, SharedStore};
use glance_library::store::{HeaderRead, Location, MetadataStore};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod files_support;
use files_support::headers;

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(tag: &str) -> Dir {
    let raw = std::env::temp_dir().join(format!("glance-library-{tag}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(raw.join("clips")).unwrap();
    Dir(std::fs::canonicalize(&raw).unwrap())
}

fn close(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-6,
        (None, None) => true,
        _ => false,
    }
}

#[test]
fn the_header_states_length_rate_and_size_of_other_containers() {
    let dir = scratch("container-numbers");
    for (name, bytes, label, duration, fps, size) in headers::timed_cases() {
        let path = dir.0.join(&name);
        std::fs::write(&path, bytes).unwrap();
        let info = extract_info(&path);
        assert_eq!(info.stored_codec(), label, "{name}");
        assert!(close(info.duration, duration), "{name}: {:?} != {duration:?}", info.duration);
        assert!(close(info.fps, fps), "{name}: {:?} != {fps:?}", info.fps);
        assert_eq!(info.size, size, "{name}");
    }
}

fn file_indexer(db: &Path) -> (Indexer, SharedStore, Arc<Mutex<Vec<IndexerEvent>>>) {
    let s: SharedStore = Arc::new(Mutex::new(MetadataStore::open_with(Location::File(db.to_path_buf()), Box::new(Default::default)).unwrap()));
    let events = Arc::new(Mutex::new(Vec::new()));
    let e = events.clone();
    let ix = Indexer::with(s.clone(), Arc::new(glance_library::hashing::HashingService::new()), Some(Arc::new(move |ev| e.lock().unwrap().push(ev))));
    (ix, s, events)
}

/// The indexer's lines that start with `prefix`.
fn diag(events: &Mutex<Vec<IndexerEvent>>, prefix: &str) -> Vec<String> {
    events.lock().unwrap().iter().filter_map(|e| if let IndexerEvent::Diag(d) = e { d.starts_with(prefix).then(|| d.clone()) } else { None }).collect()
}

/// (file name, duration, rate, width, height) of every row, sorted.
type Facts = Vec<(String, Option<f64>, Option<f64>, Option<i64>, Option<i64>)>;

fn facts(s: &SharedStore) -> Facts {
    let mut rows: Facts = s
        .lock()
        .unwrap()
        .fetch_all()
        .unwrap()
        .into_iter()
        .map(|r| (r.current_path.rsplit('/').next().unwrap().to_string(), r.duration_sec, r.frame_rate, r.video_width, r.video_height))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

/// (file name, duration, rate, size) a clip should have.
type Want = Vec<(String, Option<f64>, Option<f64>, Option<(u32, u32)>)>;

/// Every timed case and two files that state no length (a live WebM is in the timed cases; a damaged Matroska file).
fn write_clips(dir: &Path) -> Want {
    let mut want = Vec::new();
    for (name, bytes, _, duration, fps, size) in headers::timed_cases() {
        std::fs::write(dir.join(&name), bytes).unwrap();
        want.push((name, duration, fps, size));
    }
    let no_length = headers::codec_cases().into_iter().find(|(n, ..)| n == "ebml.mkv").unwrap();
    std::fs::write(dir.join(&no_length.0), no_length.1).unwrap();
    want.push((no_length.0, None, None, None));
    want.sort_by(|a, b| a.0.cmp(&b.0));
    want
}

fn assert_stored(got: &Facts, want: &Want) {
    assert_eq!(got.len(), want.len());
    for ((name, d, r, w, h), (wname, wd, wr, ws)) in got.iter().zip(want) {
        assert_eq!(name, wname);
        assert!(close(*d, *wd), "{name}: duration {d:?} != {wd:?}");
        // Swift's sentinel: 0 = tried, none.
        assert!(close(*r, Some(wr.unwrap_or(0.0))), "{name}: rate {r:?} != {wr:?}");
        let (ww, wh) = ws.map_or((0, 0), |(w, h)| (i64::from(w), i64::from(h)));
        assert_eq!((*w, *h), (Some(ww), Some(wh)), "{name}");
    }
}

#[test]
fn indexed_clips_keep_their_numbers_and_are_read_once() {
    let root = scratch("container-index");
    let dir = root.0.join("clips");
    let want = write_clips(&dir);
    let none = HashSet::new();
    let (ix, s, events) = file_indexer(&root.0.join("library.sqlite"));
    let pass = || ix.handle_fs_event(std::slice::from_ref(&dir), std::slice::from_ref(&dir), &none);

    // New clips: the numbers come with their rows; nothing is backfilled.
    pass();
    assert_stored(&facts(&s), &want);
    assert!(diag(&events, "codec backfill").is_empty());
    // The next passes read no header, though two files state no length.
    pass();
    pass();
    assert!(diag(&events, "codec backfill").is_empty() && diag(&events, "5.2.b").is_empty(), "a settled clip was read again");
    assert_stored(&facts(&s), &want);
}

#[test]
fn a_library_0_18_1_left_is_completed_once_then_settles() {
    let root = scratch("container-upgrade");
    let dir = root.0.join("clips");
    let want = write_clips(&dir);
    // A DNxHR clip filed under AVdn, which 0.18.1 labelled by its FourCC.
    let dnx = headers::codec_cases().into_iter().find(|(n, ..)| n == "dnxhr-as-avdn.mov").unwrap();
    std::fs::write(dir.join(&dnx.0), &dnx.1).unwrap();
    let db = root.0.join("library.sqlite");
    let none = HashSet::new();

    // The library as 0.18.1 left it: no length, rate 0 and size 0 ("tried, none") for the other containers, their
    // codec named, reader 1; the DNx clip labelled "AVdn".
    {
        let (ix, s, _) = file_indexer(&db);
        ix.handle_fs_event(std::slice::from_ref(&dir), std::slice::from_ref(&dir), &none);
        let st = s.lock().unwrap();
        st.connection()
            .execute_batch(
                "UPDATE clips SET duration_sec = NULL, frame_rate = 0, video_width = 0, video_height = 0
                   WHERE current_path NOT LIKE '%.mov';
                 UPDATE clip_codec SET reader = 1;
                 UPDATE clip_codec SET codec = 'AVdn' WHERE clip_id IN (SELECT clip_id FROM clips WHERE current_path LIKE '%dnxhr-as-avdn.mov');",
            )
            .unwrap();
    }
    let (ix, s, events) = file_indexer(&db);
    let pass = || ix.handle_fs_event(std::slice::from_ref(&dir), std::slice::from_ref(&dir), &none);
    let reads = || s.lock().unwrap().header_reads_under(&dir.to_string_lossy()).unwrap();
    assert!(reads().values().all(|r| !r.settled()));
    assert!(reads().values().any(HeaderRead::label_outdated), "AVdn and the empty label are outdated");

    // One pass: every row 0.18.1 left short is read once (the 5 timed files, the DNx clip, the damaged Matroska file).
    pass();
    let lines = diag(&events, "codec backfill");
    assert_eq!(lines.len(), 1, "{lines:?}");
    let all = want.len() + 1;
    assert!(lines[0].ends_with(&format!("of {all}")), "{}", lines[0]);
    let mut stored = facts(&s);
    stored.retain(|(n, ..)| n != &dnx.0);
    assert_stored(&stored, &want);
    let cells = s.lock().unwrap().cell_metadata_by_path(&[dir.join(&dnx.0).to_string_lossy().into_owned()]).unwrap();
    assert_eq!(cells.values().next().unwrap().codec.as_deref(), Some("DNxHR"));
    assert!(reads().values().all(HeaderRead::settled));

    // Settled: the next pass reads nothing, though the live WebM and the damaged Matroska file have no length.
    pass();
    assert_eq!(diag(&events, "codec backfill").len(), 1);
}

// File permissions are the way to make a file unopenable here: Unix only (CI checks the Windows build).
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_opened_is_not_settled() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("container-unreadable");
    let dir = root.0.join("clips");
    let (name, bytes, ..) = headers::timed_cases().into_iter().next().unwrap();
    let path = dir.join(&name);
    std::fs::write(&path, bytes).unwrap();
    let db = root.0.join("library.sqlite");
    let none = HashSet::new();
    let (ix, s, events) = file_indexer(&db);
    let pass = || ix.handle_fs_event(std::slice::from_ref(&dir), std::slice::from_ref(&dir), &none);
    pass();
    // As 0.18.1 left it; then the file cannot be opened (its size and time unchanged: a cache hit).
    s.lock().unwrap().connection().execute_batch("UPDATE clips SET duration_sec = NULL; UPDATE clip_codec SET reader = 1;").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&path).is_ok() {
        // Running as root: permissions do not stop the read, so the case cannot be made here.
        return;
    }
    pass();
    assert!(diag(&events, "codec backfill").is_empty(), "nothing was read, nothing recorded");
    assert!(!s.lock().unwrap().header_reads_under(&dir.to_string_lossy()).unwrap().values().next().unwrap().settled());
    // Readable again: read and settled.
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    pass();
    assert_eq!(diag(&events, "codec backfill").len(), 1);
    assert!(s.lock().unwrap().header_reads_under(&dir.to_string_lossy()).unwrap().values().all(HeaderRead::settled));
    assert!(facts(&s)[0].1.is_some());
}

#[test]
fn header_read_rules() {
    let read = |codec: &str, reader: i64| HeaderRead { codec: codec.into(), reader };
    let today = glance_library::schema::CODEC_READER;
    assert!(read("", today).settled() && !read("", today).label_outdated());
    assert!(!read("H.264", today - 1).settled());
    // Outdated: an empty label, or a FourCC shown as stored that today's table names.
    for codec in ["", "AVdn", "AVdh", "png", "CFHD", "v210", "2vuy"] {
        assert!(read(codec, today - 1).label_outdated(), "{codec:?}");
    }
    // Names, and FourCCs today's table does not name either, are not.
    for codec in ["H.264", "HAP Q", "DXV3 HQ", "DNxHR", "VP9", "AV1", "HAP", "xyzw", "dvh1", "ProRes 422 HQ"] {
        assert!(!read(codec, today - 1).label_outdated(), "{codec:?}");
    }
}
