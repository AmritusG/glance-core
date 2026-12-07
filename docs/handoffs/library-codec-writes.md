Project:    glance-core
pass:       library-codec-writes
STATUS:     COMPLETE
parent:     e1d333b
result:     this commit, tagged v0.9.9 (its id and push: in the mailbox copy)
written_at: 2026-12-07

# library-codec-writes: the codec rides in the row's transaction (v0.9.9)

Follow-up to library-codec (v0.9.7), from the same brief
(`~/claude-handoffs/macrate-rs_2026-12-07_codec-column-and-rating-keys_brief.md`). MaCrate 0.18.0 pins this tag.

## Why

MaCrate's 18,000-clip index bench (macrate-rs `docs/data/p6/`) on v0.9.7 measured the first index at 77.1 s
(median of 3) against 54.7 s on v0.9.6. The upgrade pass, which reads every codec once, took 35.9 s.
- v0.9.7 wrote each new row's codec with its own statement outside the row's transaction.
- The library keeps the rollback journal (Swift's), so every commit costs journal fsyncs, and v0.9.7 doubled the
  commits per new row. The backfill likewise committed once per clip.
- A `sample` of the first index shows fsync as the largest leaf.

## What changed (glance-library)

- `MetadataStore::upsert_with_codec(row, tags, codec)`: Swift's `upsert` and the codec insert in **one**
  transaction. The indexer uses it for new rows, so a new row costs one commit again, as in Swift and v0.9.6.
- `MetadataStore::set_codecs(&[(clip_id, codec)])`: one transaction for many. The backfill collects the codecs it
  reads and writes them once at the end of the folder: one commit instead of one per clip on the first launch after
  the upgrade.
- `set_codec` stays, now through `set_codecs`. `upsert` is unchanged (Swift's statement text and order).

## Proof

- Behaviour is unchanged: `tests/codec_store.rs` covers the indexer writing new rows' codecs, the backfill once and
  then no header reads, and the store API. Gates (`docs/data/library-codec-writes/gates.txt`): fmt, clippy, deny,
  build and path-guard green; tests 480 passed / 1 failed, the known `files_swift_parity`.
- Timing is MaCrate's bench (macrate-rs `docs/data/p6/index-*.txt`). On the home machine the first-index numbers
  are fsync-bound and noisy (a Time Machine backup and other sessions were running), so they are reported as
  medians and minimums of interleaved runs.

## For the apps

- MaCrate 0.18.0 pins v0.9.9. v0.9.9 also carries v0.9.8's Syphon fix (glance-platform), which MaCrate doesn't use.
