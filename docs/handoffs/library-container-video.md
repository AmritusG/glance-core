Project:    glance-core
pass:       library-container-video
STATUS:     COMPLETE
parent:     cb2ad0c
result:     this commit, tagged v0.9.13 (its id and push: in the mailbox copy)
written_at: 2026-12-08

# library-container-video: length, rate and size of MKV / WebM / AVI / MXF clips; a header read once (v0.9.13)

From the macrate-rs brief `~/claude-handoffs/macrate-rs_2026-12-08_length-size-other-containers_brief.md`
(MaCrate 0.18.2). Before this release, MaCrate 0.18.1 had three problems:
- It showed no length or size for Matroska / WebM, AVI and MXF clips.
- It read those clips' headers again on every launch, because a NULL duration is retried (+87 ms per launch on the
  18,000-clip fixture).
- It labelled DNxHD / DNxHR in a MOV with its FourCC, `AVdn`.

## What changed (glance-library)

- DXVKit Plus **v0.17.0** (`container_video`, `names::track_codec_label`, 74 more FourCC names; DXVKit Plus
  `docs/handoffs/w13-container-video.md`).
- **`header::extract_info`**, for a file without a QuickTime video track: `container_video` gives the duration,
  rate and size the header states, and the codec. Anything unstated stays `None`; nothing is guessed.
  - `VideoCodec::Container` is renamed to `VideoCodec::Named(&'static str)`.
  - A QuickTime `AVdn` / `AVdh` track is named by its first frame's VC-3 compression ID (`dnx_name`: reads 44 bytes
    of sample 0), else by its FourCC.
- **A header is read once.** `schema::CODEC_READER` = 2, and `store::HeaderRead { codec, reader }` comes from
  `MetadataStore::header_reads_under(prefix)`. That function replaces `codec_clip_ids_under`.
  - `HeaderRead::settled()` means `reader >= CODEC_READER`: today's readers read this content. The indexer never
    reads it again, even when it has no length. Swift's rule, a NULL duration retried on every pass, still applies to
    rows without a today's row (Swift's own and older MaCrate's).
  - `HeaderRead::label_outdated()`: a row from an older reader whose label is empty, or whose label is a FourCC that
    today's name table names (`AVdn`, `png`, `CFHD`, …).
  - The indexer's cache-hit decision is now `indexer::backfill_item`:
    - Settled: nothing.
    - Otherwise: read when the length, rate or size was never tried (NULL), no codec is recorded, the label is
      outdated, or an older reader left a rate or size of 0.
  - Writes:
    - A rate or size never tried is written either way (0 means "tried, none", as in Swift).
    - A 0 left by an older reader is replaced only by a value.
    - Every item read writes its codec row with reader 2, which settles it.
    - A file that cannot be opened (`File::open` fails: a volume going away) gets no row, so it is read on a later
      pass.
- No migration. `clip_codec` and its `reader` column are as v0.9.11 created them, and Swift's tables get only the
  values Swift itself stores (duration, frame_rate, video_width / video_height).

## Proof

- `tests/container_numbers.rs` (new, 5 tests):
  - `extract_info` on generated MKV / WebM / AVI / MXF headers (29.97 / 25 / 60 / 50 fps, a top-down DIB, a live
    WebM without a length).
  - An indexed library: three passes, nothing backfilled after the first.
  - A library as 0.18.1 left it (no length, rate / size 0, reader 1, a DNxHR clip labelled `AVdn`): one pass reads
    all 7 such rows, stores the numbers, labels the DNxHR clip, settles them all; the next pass reads nothing.
  - An unreadable file is not settled, and is read once it can be opened.
  - The `HeaderRead` rules.
- `codec_labels`: + `dnxhd.mov`, `dnxhr-as-avdn.mov`, `dnxhd-as-avdh.mov`, `dnx-no-id.mov`, `CFHD.mov`; `png ` is
  now "PNG".
- `codec_store::blank_codecs_from_older_readers_are_read_once_more`: rewritten for the new rule. Every row read
  becomes today's; a 0.18.0 label on a row that lacks nothing is kept unread.
- Negative controls (each undone; the files compared byte for byte):
  - Ignoring `settled`: 2 tests fail.
  - Dropping the open check: 1 fails.
  - Treating only empty labels as outdated: 2 fail.
- Real muxers: `docs/data/library-container-video/real-muxers.txt`. `extract_info` and ffprobe agree on all 46
  FFmpeg files (length, rate, size), and 8 DNx MOVs are named by their compression ID.
- Gates: `docs/data/library-container-video/gates.txt`. 6 / 6 pass.
  - Tests with GLANCE_REQUIRE_GPU: 490 / 0.
  - With GLANCE_TESTFILES set: 489 / 1, the known files_swift_parity miss (clipS_ProRes 4444.mov is missing from
    the test media folder).

## Not done

- AVI OpenDML `dmlh` and MXF SegmentedFrame: as DXVKit Plus w13 says.
- Measuring the launch time is MaCrate's part (its index bench on the 18,000-clip fixture).
