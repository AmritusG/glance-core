Project:    glance-core
pass:       library-codec
STATUS:     COMPLETE
parent:     ceaa9e3
result:     this commit, tagged v0.9.7 (its id and push: in the mailbox copy)
written_at: 2026-12-07

# library-codec: every clip's codec at index time, and a codec sort (v0.9.7)

Brief: `~/claude-handoffs/macrate-rs_2026-12-07_codec-column-and-rating-keys_brief.md` (run from the macrate-rs
session). A user asked to see each clip's codec without previewing it, and to sort by codec. The full result
(MaCrate 0.18.0, the number keys for rating) is in macrate-rs's handoff `docs/handoffs/p6-codec-column-and-rating-keys.md`.
Only MaCrate depends on glance-library.

## What changed (glance-library only)

1. `header.rs`:
   - `HeaderInfo` gained `codec: Option<VideoCodec>`: the first video track's FourCC, plus the DXV variant read
     from sample 0. It comes from the same `extract_info` call the indexer already makes, with no extra read.
   - `VideoCodec::label()` returns the preview's label: `dxv_label` for DXV, otherwise DXVKit Plus's
     `names::codec_label`.
   - `dxv_label` moved here from MaCrate's preview, so both use one function.
   - `stored_codec()` returns `""` when there is no video track or no moov (MKV / AVI / WebM / MXF), meaning "read,
     nothing found".
2. `schema.rs`: `CLIP_CODEC_DDL` defines `clip_codec (clip_id TEXT PRIMARY KEY, codec TEXT NOT NULL,
   updated_at REAL NOT NULL)`.
   - It is keyed by content, like Swift's `clip_alpha`.
   - It is **not** a migration: the table is created on first use, and `grdb_migrations` stays at Swift's 12 rows.
   - So a library stays schema-identical to Swift's until a codec is written. Swift MaCrate 0.16.4 and iCrate never
     name the table; that is proved with their own code in macrate-rs's library-compat stages.
3. `store.rs`:
   - New methods: `set_codec` (upsert), `codec_clip_ids_under`, `codecs_by_clip_id` (chunks of 500).
   - `ClipCellMetadata.codec` is read with a LEFT JOIN only when the table exists.
   - `query_paths` creates the table before a codec-sorted query.
4. `indexer.rs`:
   - New rows get their codec from the header read they already had.
   - Cache hits without a recorded codec join the existing 8-thread backfill, so every clip is read once, after the
     upgrade.
   - Diag line: `codec backfill under <folder>: codec=N none=M of n`.
   - Swift's three backfill lines still count only the duration / rate / size items.
5. `filter.rs` / `query.rs` / `sorting.rs`:
   - `ClipSort::CodecAZ`: raw value `codecAZ`, shown as "Codec (A → Z)", after Duration in `ALL`.
   - SQL ordering: clips with no codec go last, then by label case-insensitively, then `LOWER(current_path)`, then
     clip_id. The join is added only for this sort; every other sort's plan text is unchanged (tested).
   - The folder sort `by_label` uses the same order: ASCII-lowercase label, missing last, ties by name.
   - Swift ignores the unknown raw value in presets and defaults (LibraryQueryState.swift:103,
     MetadataStore.swift:1612).

## Proof

- `tests/codec_labels.rs`:
  - Every synthetic fixture format gets its label: the six DXV variants, the HAP family, ProRes, H.264, HEVC,
    others, an unknown FourCC, audio before video, and no video.
  - Each label equals what `glance_media::route` gives the preview.
- `tests/codec_store.rs`:
  - The table appears only on a write (migrations stay at 12).
  - Sort order; cells; the folder sort equals the query order; the raw value and plan.
  - The indexer writes the codecs of new rows, backfills once after `DELETE FROM clip_codec` (with the expected diag
    line), then reads no header on a third pass.
- Gates (`docs/data/library-codec/gates.txt`): fmt, clippy, deny, build and path-guard green. Tests: 480 passed,
  1 failed, the known `files_swift_parity` (clipS_ProRes 4444.mov missing from the test media folder).
- Fixtures are synthetic bytes in `tests/files_support/headers.rs`. No media, names or paths.

## Known limits

- MKV / WebM / AVI / MXF clips get no codec. DXVKit Plus's Matroska codec reader is private; a public FourCC
  reader there would cover them.

## For the apps

- MaCrate: pin v0.9.7 in 0.18.0 (this pass). Glance, CueGlance, GlEnc: they don't use glance-library; nothing to do.
