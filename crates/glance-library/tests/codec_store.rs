//! MaCrate 0.18's codec column: the `clip_codec` table (created on first use, outside Swift's migrations), the codec
//! sort in the library query and in the folder sort (the same order), the cell read, and the indexer writing a new
//! clip's codec from the header read it already does and backfilling the rows indexed before 0.18 once.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use glance_library::filter::{ClipFilter, ClipSort};
use glance_library::indexer::{Indexer, IndexerEvent, SharedStore};
use glance_library::sorting::{SortableClip, apply};
use glance_library::store::{ClipRow, Location, MetadataStore};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod files_support;
use files_support::headers;

fn store() -> MetadataStore {
    MetadataStore::open_with(Location::InMemory, Box::new(Default::default)).unwrap()
}

fn has_table(s: &MetadataStore) -> bool {
    s.connection().query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name = 'clip_codec')", [], |r| r.get::<_, bool>(0)).unwrap()
}

fn row(id: &str, name: &str) -> ClipRow {
    ClipRow::new(id, format!("/lib/{name}"), 1, 1.0, 1.0, 1.0)
}

/// (content id, file name, codec label; `None` = never read).
const CLIPS: [(&str, &str, Option<&str>); 9] = [
    ("a:1", "zeta.mov", Some("HAP Q")),
    ("b:1", "alpha.mov", Some("HAP Q")),
    ("c:1", "mid.mov", Some("DXV3 HQ")),
    ("d:1", "beta.mov", Some("dxv3")),
    ("e:1", "gamma.mov", Some("H.264")),
    ("f:1", "delta.mov", Some("ProRes 4444")),
    ("g:1", "unread.mov", None),
    ("h:1", "none.mkv", Some("")),
    ("i:1", "apple.mov", Some("HAP")),
];

const ORDER: [&str; 9] = ["beta.mov", "mid.mov", "gamma.mov", "apple.mov", "alpha.mov", "zeta.mov", "delta.mov", "none.mkv", "unread.mov"];

#[test]
fn the_table_appears_only_when_a_codec_is_written() {
    let mut s = store();
    assert!(!has_table(&s));
    s.upsert(&row("a:1", "a.mov"), &[]).unwrap();
    // Reads and the other sorts leave the schema alone.
    let cells = s.cell_metadata_by_path(&["/lib/a.mov".to_string()]).unwrap();
    assert_eq!(cells["/lib/a.mov"].codec, None);
    s.query_paths("", &ClipFilter::default(), ClipSort::FilenameAZ).unwrap();
    assert!(s.codec_clip_ids_under("/lib").unwrap().is_empty());
    assert!(!has_table(&s));
    s.set_codec("a:1", "HAP Q").unwrap();
    assert!(has_table(&s));
    // Not one of Swift's migrations.
    let ids: i64 = s.connection().query_row("SELECT COUNT(*) FROM grdb_migrations", [], |r| r.get(0)).unwrap();
    assert_eq!(ids, 12);
}

#[test]
fn the_codec_sort_groups_by_label_then_name_with_unknown_last() {
    let mut s = store();
    for (id, name, codec) in CLIPS {
        s.upsert(&row(id, name), &[]).unwrap();
        if let Some(c) = codec {
            s.set_codec(id, c).unwrap();
        }
    }
    let got: Vec<String> = s.query_paths("", &ClipFilter::default(), ClipSort::CodecAZ).unwrap().into_iter().map(|p| p.replace("/lib/", "")).collect();
    assert_eq!(got, ORDER);
    // The cell read carries the label; an empty one ("read, none") is no label.
    let paths: Vec<String> = CLIPS.iter().map(|(_, n, _)| format!("/lib/{n}")).collect();
    let cells = s.cell_metadata_by_path(&paths).unwrap();
    assert_eq!(cells["/lib/zeta.mov"].codec.as_deref(), Some("HAP Q"));
    assert_eq!(cells["/lib/none.mkv"].codec, None);
    assert_eq!(cells["/lib/unread.mov"].codec, None);
    let by_id = s.codecs_by_clip_id(&["a:1".into(), "h:1".into(), "g:1".into()]).unwrap();
    assert_eq!(by_id.len(), 1);
    assert_eq!(by_id["a:1"], "HAP Q");
    // A rewrite replaces the label.
    s.set_codec("a:1", "HAP Q Alpha").unwrap();
    assert_eq!(s.codecs_by_clip_id(&["a:1".into()]).unwrap()["a:1"], "HAP Q Alpha");
}

#[derive(Clone)]
struct F(&'static str, Option<&'static str>);

impl SortableClip for F {
    fn display_name(&self) -> &str {
        self.0
    }
    fn mtime(&self) -> f64 {
        0.0
    }
    fn duration_sec(&self) -> Option<f64> {
        None
    }
    fn codec(&self) -> Option<&str> {
        self.1
    }
}

#[test]
fn the_folder_sort_orders_as_the_library_query() {
    let files: Vec<F> = CLIPS.iter().rev().map(|(_, n, c)| F(n, *c)).collect();
    let got: Vec<&str> = apply(&files, ClipSort::CodecAZ, 0).iter().map(|f| f.0).collect();
    assert_eq!(got, ORDER);
}

#[test]
fn the_sort_has_its_raw_value_and_name() {
    assert_eq!(ClipSort::from_raw_value("codecAZ"), Some(ClipSort::CodecAZ));
    assert_eq!(ClipSort::CodecAZ.display_name(), "Codec (A \u{2192} Z)");
    assert!(ClipSort::ALL.contains(&ClipSort::CodecAZ));
    let plan = glance_library::query::build_query_plan("", &ClipFilter::default(), ClipSort::CodecAZ, None);
    assert!(plan.sql.contains("LEFT JOIN clip_codec k ON k.clip_id = c.clip_id"), "{}", plan.sql);
    // Every other sort's statement is Swift's (no codec join).
    for s in ClipSort::ALL.into_iter().filter(|s| *s != ClipSort::CodecAZ) {
        assert!(!glance_library::query::build_query_plan("", &ClipFilter::default(), s, None).sql.contains("clip_codec"), "{s:?}");
    }
}

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn indexer() -> (Indexer, SharedStore, Arc<Mutex<Vec<IndexerEvent>>>) {
    let s: SharedStore = Arc::new(Mutex::new(store()));
    let events = Arc::new(Mutex::new(Vec::new()));
    let e = events.clone();
    let ix = Indexer::with(s.clone(), Arc::new(glance_library::hashing::HashingService::new()), Some(Arc::new(move |ev| e.lock().unwrap().push(ev))));
    (ix, s, events)
}

fn diag(events: &Mutex<Vec<IndexerEvent>>, prefix: &str) -> Vec<String> {
    events.lock().unwrap().iter().filter_map(|e| if let IndexerEvent::Diag(d) = e { d.starts_with(prefix).then(|| d.clone()) } else { None }).collect()
}

fn labels(s: &SharedStore, dir: &Path) -> Vec<(String, Option<String>)> {
    let st = s.lock().unwrap();
    let mut paths: Vec<String> = st.fetch_all().unwrap().into_iter().map(|r| r.current_path).collect();
    paths.sort();
    let cells = st.cell_metadata_by_path(&paths).unwrap();
    paths.iter().map(|p| (p.replace(&format!("{}/", dir.display()), ""), cells[p].codec.clone())).collect()
}

#[test]
fn the_indexer_writes_new_clips_codecs_and_backfills_older_rows_once() {
    let raw = std::env::temp_dir().join(format!("glance-library-codec-index-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&raw).unwrap();
    let dir = Dir(std::fs::canonicalize(&raw).unwrap());
    let cases = headers::codec_cases();
    let mut want = Vec::new();
    for (name, bytes, label) in &cases {
        // Distinct contents (the clip id hashes the bytes): a byte of the name appended.
        let mut b = bytes.clone();
        b.extend_from_slice(name.as_bytes());
        std::fs::write(dir.0.join(name), b).unwrap();
        want.push((name.clone(), (!label.is_empty()).then(|| label.to_string())));
    }
    want.sort();
    let none = HashSet::new();

    // A first pass: every clip is new; its codec comes with its row.
    let (ix, s, events) = indexer();
    ix.handle_fs_event(std::slice::from_ref(&dir.0), std::slice::from_ref(&dir.0), &none);
    assert_eq!(labels(&s, &dir.0), want);
    assert!(diag(&events, "codec backfill").is_empty(), "new rows need no backfill");

    // A library indexed before 0.18: rows without a codec (the table dropped) are backfilled on the next pass.
    s.lock().unwrap().connection().execute_batch("DELETE FROM clip_codec").unwrap();
    ix.handle_fs_event(std::slice::from_ref(&dir.0), std::slice::from_ref(&dir.0), &none);
    assert_eq!(labels(&s, &dir.0), want);
    let lines = diag(&events, "codec backfill");
    assert_eq!(lines.len(), 1, "{lines:?}");
    let named = want.iter().filter(|(_, l)| l.is_some()).count();
    let n = want.len();
    assert!(lines[0].ends_with(&format!("codec={named} none={} of {n}", n - named)), "{}", lines[0]);
    // Swift's backfill lines are not written for codec-only items.
    assert!(diag(&events, "v10 frame-rate backfill").is_empty() && diag(&events, "v11 video-size backfill").is_empty());

    // Once recorded, a pass reads no header for it.
    ix.handle_fs_event(std::slice::from_ref(&dir.0), std::slice::from_ref(&dir.0), &none);
    assert_eq!(diag(&events, "codec backfill").len(), 1);
}
