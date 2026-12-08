Project:    glance-core
pass:       library-container-codecs
STATUS:     COMPLETE
parent:     5141515
result:     this commit, tagged v0.9.11 (its id and push: in the mailbox copy)
written_at: 2026-12-08

# library-container-codecs: MKV / WebM / AVI / MXF clips get their codec (v0.9.11)

From the macrate-rs brief `~/claude-handoffs/macrate-rs_2026-12-08_codec-labels-all-formats-and-tidy_brief.md`
(MaCrate 0.18.1). MaCrate 0.18.0 named the codec of QuickTime / MP4 clips only; Matroska / WebM, AVI and MXF clips
were stored as "read, none".

## How it landed (read this first)

The source half of this pass is in **0c014cf** (v0.9.10), not in this commit. The output-window-on-projector
session committed while this work sat uncommitted in the same working tree, so its commit carries
`crates/glance-library/src/{header,schema,store}.rs`, `crates/glance-media/src/lib.rs` and the DXVKit Plus pin
v0.15.2 → v0.16.0 (Cargo.toml, Cargo.lock), and its message does not say so. Both sessions were told; history was
left as it is (main is protected and was already pushed). This commit adds the tests, this handoff, the gates record
and version 0.9.11. MaCrate pins v0.9.11.

## What changed (glance-library, glance-media)

- DXVKit Plus **v0.16.0**: `container_codec` (the codec of Matroska / WebM, AVI and MXF files from their headers;
  DXVKit Plus `docs/handoffs/w12-container-codecs.md`). glance-media re-exports it.
- `header::extract_info`: a file without a QuickTime video track is asked of `container_video_codec`. A recognised
  container gives `VideoCodec::Container(name)`, or no codec when its identifier has no name (nothing guessed), and
  no QuickTime walk follows. Duration, rate and size of these containers stay unread, as before.
- `VideoCodec` is now an enum: `SampleEntry { fourcc, dxv }` (as before) or `Container(&'static str)`.
  `label()` is unchanged for QuickTime files. MaCrate does not name the type.
- `clip_codec.reader` (INTEGER NOT NULL DEFAULT 0), `schema::CODEC_READER` = 1: the reader generation that wrote a
  row. New tables have the column. A 0.18.0 table gets it (`ALTER TABLE … ADD COLUMN`) on the first codec write,
  like the table itself. It is not a migration: `grdb_migrations` keeps Swift's 12 rows.
  - Every write records `reader = 1`.
  - `codec_clip_ids_under` counts a row as recorded when it has a label, or when it is empty with `reader >= 1`. So
    an empty row from 0.18.0 is read once more: on a 0.18.0 library, the first pass re-reads the blank rows and the
    containers get their labels.
  - A 0.18.0 build writing into a 0.18.1 table (a downgrade and back) leaves `reader` at its default 0, so its empty
    rows are read again too.
  - Labels from 0.18.0 are kept and never re-read.
  - The column is looked up on every backfill query, because another connection may have added it. A failed
    `ALTER` is an error only when the column is still missing.

## Proof

- `tests/codec_labels.rs` over `files_support/headers.rs::codec_cases`, now with 8 Matroska / WebM, 6 AVI and
  6 MXF files (VP9, AV1, VP8, H.264, HEVC, ProRes 422 HQ, HAP; H.264, Motion JPEG, MPEG-4, HAP Q, DNxHD; DNxHD,
  DNxHR, MPEG-2, H.264, ProRes 4444) and one unknown identifier per container. The unknown ones get `""`.
- `tests/codec_store.rs::blank_codecs_from_older_readers_are_read_once_more`, on a library file:
  - Rebuilds the state 0.18.0 leaves: its 3-column table, labels for the QuickTime clips, empty for the rest.
  - One pass reads the empty rows once (`codec=17 none=7`), names the containers and adds `reader`. The 0.18.0 labels
    keep `reader` 0.
  - The next pass reads nothing.
  - A 0.18.0-style write of an empty row is read again once.
  - Negative control: with the rule removed from the column branch, the test fails at the downgrade step. The first
    pass exercises the no-column branch.
- The old codec tests pass unchanged (the indexer backfill-once test, the sort, the cell read).
- Gates (`docs/data/library-container-codecs/gates.txt`): 6 / 6, tests 484 / 0 with `GLANCE_REQUIRE_GPU=1`.
  `GLANCE_TESTFILES` was not set: the test media folder is not named in any record this session could read, so the
  media tests (`files_swift_parity` among them) skipped. The earlier 480 / 1 was that suite's known missing file.
