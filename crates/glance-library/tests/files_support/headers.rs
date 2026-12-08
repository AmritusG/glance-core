//! Small movies written byte by byte for the header cross-test (ours, generated; laid out from Apple's QuickTime
//! File Format documentation and ISO/IEC 14496-12): the box layouts MaCrate's `ContainerDurationReader` and
//! GlanceCore's DXV / HAP demuxers must agree on — `moov` first or last, 64-bit and to-the-end box sizes,
//! version 0 and 1 headers, turned and mirrored track matrices, variable frame durations, empty and short tables,
//! audio-only and two-track movies, broken boxes, zero time scales and sizes, DXV and HAP tracks with valid and
//! invalid packets, and files that are not QuickTime at all.
#![allow(dead_code)]

fn atom(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    v.extend_from_slice(kind);
    v.extend_from_slice(body);
    v
}

fn be32(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}

/// One track.
#[derive(Clone)]
pub struct Track {
    pub fourcc: [u8; 4],
    pub handler: [u8; 4],
    pub width: u16,
    pub height: u16,
    pub timescale: u32,
    pub duration: u64,
    pub mdhd_v1: bool,
    pub tkhd_v1: bool,
    /// a b u c d v x y w.
    pub matrix: [u32; 9],
    pub stts: Vec<(u32, u32)>,
    /// `stts` entry count written (may lie).
    pub stts_count: Option<u32>,
    pub samples: Vec<Vec<u8>>,
    pub minf: bool,
    pub hdlr: bool,
}

const IDENTITY: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];
const ROT90: [u32; 9] = [0, 0x0001_0000, 0, 0xFFFF_0000, 0, 0, 0, 0, 0x4000_0000];
const ROT270: [u32; 9] = [0, 0xFFFF_0000, 0, 0x0001_0000, 0, 0, 0, 0, 0x4000_0000];
const ROT180: [u32; 9] = [0xFFFF_0000, 0, 0, 0, 0xFFFF_0000, 0, 0, 0, 0x4000_0000];
const MIRROR: [u32; 9] = [0xFFFF_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

fn video(fourcc: &[u8; 4], w: u16, h: u16, frames: u32, packet: &[u8]) -> Track {
    Track {
        fourcc: *fourcc,
        handler: *b"vide",
        width: w,
        height: h,
        timescale: 30_000,
        duration: u64::from(frames) * 1001,
        mdhd_v1: false,
        tkhd_v1: false,
        matrix: IDENTITY,
        stts: vec![(frames, 1001)],
        stts_count: None,
        samples: (0..frames).map(|_| packet.to_vec()).collect(),
        minf: true,
        hdlr: true,
    }
}

fn audio(frames: u32) -> Track {
    Track {
        fourcc: *b"sowt",
        handler: *b"soun",
        timescale: 48_000,
        duration: u64::from(frames) * 1024,
        stts: vec![(frames, 1024)],
        ..video(b"sowt", 0, 0, frames, &[0; 4])
    }
}

/// A DXV3 DXT1 packet with a valid header (tag, version, stored flag, payload size) and raw blocks.
pub fn dxv_packet() -> Vec<u8> {
    let payload = vec![0x5Au8; 64];
    [&b"1TXD"[..], &[4, 0, 1, 0], &(payload.len() as u32).to_le_bytes(), &payload].concat()
}

/// A HAP section of uncompressed DXT1 blocks.
pub fn hap_packet() -> Vec<u8> {
    let body = vec![0xA5u8; 64];
    let l = (body.len() as u32).to_le_bytes();
    [&[l[0], l[1], l[2], 0xAB][..], &body].concat()
}

fn trak(t: &Track, first_offset: u32) -> Vec<u8> {
    let mut tkhd = Vec::new();
    if t.tkhd_v1 {
        tkhd.extend([1, 0, 0, 7]);
        tkhd.extend([0u8; 16]); // creation, modification
        tkhd.extend(be32(1)); // track id
        tkhd.extend([0u8; 4]);
        tkhd.extend(t.duration.to_be_bytes());
    } else {
        tkhd.extend([0, 0, 0, 7]);
        tkhd.extend([0u8; 8]);
        tkhd.extend(be32(1));
        tkhd.extend([0u8; 4]);
        tkhd.extend(be32(t.duration as u32));
    }
    tkhd.extend([0u8; 8]); // reserved
    tkhd.extend([0u8; 8]); // layer, alternate group, volume, reserved
    t.matrix.iter().for_each(|m| tkhd.extend(be32(*m)));
    tkhd.extend(be32(u32::from(t.width) << 16));
    tkhd.extend(be32(u32::from(t.height) << 16));
    let mut mdhd = Vec::new();
    if t.mdhd_v1 {
        mdhd.extend([1, 0, 0, 0]);
        mdhd.extend([0u8; 16]);
        mdhd.extend(be32(t.timescale));
        mdhd.extend(t.duration.to_be_bytes());
    } else {
        mdhd.extend([0u8; 12]);
        mdhd.extend(be32(t.timescale));
        mdhd.extend(be32(t.duration as u32));
    }
    mdhd.extend([0u8; 4]);
    let hdlr = atom(b"hdlr", &[&[0u8; 8][..], &t.handler, &[0u8; 12]].concat());
    let mut v = vec![0u8; 78];
    v[6..8].copy_from_slice(&1u16.to_be_bytes());
    v[24..26].copy_from_slice(&t.width.to_be_bytes());
    v[26..28].copy_from_slice(&t.height.to_be_bytes());
    v[74..76].copy_from_slice(&24u16.to_be_bytes());
    v[76..78].copy_from_slice(&0xFFFFu16.to_be_bytes());
    let entry = [&86u32.to_be_bytes()[..], &t.fourcc, &v].concat();
    let stsd = atom(b"stsd", &[&[0u8; 4][..], &be32(1), &entry].concat());
    let mut stts = vec![0u8; 4];
    stts.extend(be32(t.stts_count.unwrap_or(t.stts.len() as u32)));
    t.stts.iter().for_each(|(c, d)| {
        stts.extend(be32(*c));
        stts.extend(be32(*d));
    });
    let n = t.samples.len() as u32;
    let stsc = atom(b"stsc", &[&[0u8; 4][..], &be32(1), &be32(1), &be32(n.max(1)), &be32(1)].concat());
    let mut stsz = [&[0u8; 4][..], &be32(0), &be32(n)].concat();
    t.samples.iter().for_each(|s| stsz.extend(be32(s.len() as u32)));
    let stco = atom(b"stco", &[&[0u8; 4][..], &be32(1), &be32(first_offset)].concat());
    let stbl = atom(b"stbl", &[stsd, atom(b"stts", &stts), stsc, atom(b"stsz", &stsz), stco].concat());
    let mut mdia = atom(b"mdhd", &mdhd);
    if t.hdlr {
        mdia.extend(hdlr);
    }
    if t.minf {
        mdia.extend(atom(b"minf", &stbl));
    }
    atom(b"trak", &[atom(b"tkhd", &tkhd), atom(b"mdia", &mdia)].concat())
}

/// A movie: `mvhd` (version, time scale, duration), the tracks, laid out with the `moov` first or last.
pub struct Movie {
    pub mvhd: Option<(u8, u32, u64)>,
    pub tracks: Vec<Track>,
    pub moov_first: bool,
    /// The `mdat` written with a 64-bit size (`size == 1`).
    pub mdat_large: bool,
    /// The last top-level box written with `size == 0` (to the end of the file).
    pub last_size0: bool,
}

fn mvhd(version: u8, ts: u32, dur: u64) -> Vec<u8> {
    let mut b = vec![version, 0, 0, 0];
    if version == 1 {
        b.extend([0u8; 16]);
        b.extend(be32(ts));
        b.extend(dur.to_be_bytes());
    } else {
        b.extend([0u8; 8]);
        b.extend(be32(ts));
        b.extend(be32(dur as u32));
    }
    b.extend([0u8; 80]);
    atom(b"mvhd", &b)
}

impl Movie {
    fn of(tracks: Vec<Track>) -> Movie {
        Movie { mvhd: Some((0, 600, 2002)), tracks, moov_first: false, mdat_large: false, last_size0: false }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let ftyp = atom(b"ftyp", b"qt  \0\0\0\0qt  ");
        let data: Vec<u8> = self.tracks.iter().flat_map(|t| t.samples.concat()).collect();
        let mdat = |large: bool| {
            if large { [&1u32.to_be_bytes()[..], b"mdat", &((data.len() + 16) as u64).to_be_bytes(), &data].concat() } else { atom(b"mdat", &data) }
        };
        let moov = |first: u32| {
            let mut body = self.mvhd.map(|(v, ts, d)| mvhd(v, ts, d)).unwrap_or_default();
            let mut offset = first;
            for t in &self.tracks {
                body.extend(trak(t, offset));
                offset += t.samples.iter().map(|s| s.len() as u32).sum::<u32>();
            }
            atom(b"moov", &body)
        };
        let mdat_header = if self.mdat_large { 16 } else { 8 };
        let mut out = if self.moov_first {
            let size = moov(0).len();
            [ftyp.clone(), moov((ftyp.len() + size + mdat_header) as u32), mdat(self.mdat_large)].concat()
        } else {
            [ftyp.clone(), mdat(self.mdat_large), moov((ftyp.len() + mdat_header) as u32)].concat()
        };
        if self.last_size0 {
            // Rewrite the last top-level box's size as 0.
            let last = if self.moov_first { ftyp.len() + moov(0).len() } else { out.len() - moov(0).len() };
            if let Some(s) = out.get_mut(last..last + 4) {
                s.copy_from_slice(&[0, 0, 0, 0]);
            }
        }
        out
    }
}

/// Every case: (file name, bytes).
pub fn cases() -> Vec<(String, Vec<u8>)> {
    let h264 = || video(b"avc1", 1920, 1080, 10, &[0u8; 16]);
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |name: &str, bytes: Vec<u8>| out.push((name.to_string(), bytes));
    add("moov-last.mov", Movie::of(vec![h264()]).bytes());
    add("moov-first.mov", Movie { moov_first: true, ..Movie::of(vec![h264()]) }.bytes());
    add("mdat-largesize.mov", Movie { mdat_large: true, ..Movie::of(vec![h264()]) }.bytes());
    add("moov-size0.mov", Movie { last_size0: true, ..Movie::of(vec![h264()]) }.bytes());
    add("mdat-size0.mp4", Movie { moov_first: true, last_size0: true, ..Movie::of(vec![h264()]) }.bytes());
    add("mvhd-v1.mov", Movie { mvhd: Some((1, 90_000, 5_000_000_000)), ..Movie::of(vec![h264()]) }.bytes());
    add("mvhd-v2.mov", Movie { mvhd: Some((2, 600, 600)), ..Movie::of(vec![h264()]) }.bytes());
    add("mvhd-ts0.mov", Movie { mvhd: Some((0, 0, 600)), ..Movie::of(vec![h264()]) }.bytes());
    add("mvhd-dur0.mov", Movie { mvhd: Some((0, 600, 0)), ..Movie::of(vec![h264()]) }.bytes());
    add("no-mvhd.mov", Movie { mvhd: None, ..Movie::of(vec![h264()]) }.bytes());
    for (name, m, v1) in
        [("rot90", ROT90, false), ("rot270", ROT270, false), ("rot180", ROT180, false), ("mirror", MIRROR, false), ("rot90-tkhd-v1", ROT90, true)]
    {
        add(&format!("{name}.mov"), Movie::of(vec![Track { matrix: m, tkhd_v1: v1, mdhd_v1: v1, ..video(b"avc1", 1080, 1920, 10, &[0u8; 16]) }]).bytes());
    }
    add("vfr.mov", Movie::of(vec![Track { stts: vec![(5, 1000), (5, 1001), (1, 500)], ..video(b"avc1", 640, 360, 11, &[0u8; 16]) }]).bytes());
    add("stts-empty.mov", Movie::of(vec![Track { stts: vec![], ..h264() }]).bytes());
    add("stts-count-lies.mov", Movie::of(vec![Track { stts_count: Some(1000), ..h264() }]).bytes());
    add("mdhd-ts0.mov", Movie::of(vec![Track { timescale: 0, ..h264() }]).bytes());
    add("mdhd-v1.mov", Movie::of(vec![Track { mdhd_v1: true, timescale: 24_000, ..h264() }]).bytes());
    add("width0.mov", Movie::of(vec![Track { width: 0, ..h264() }]).bytes());
    add("audio-only.mov", Movie::of(vec![audio(20)]).bytes());
    add("audio-then-video.mov", Movie::of(vec![audio(20), video(b"apcn", 1280, 720, 10, &[0u8; 16])]).bytes());
    add("first-video-broken.mov", Movie::of(vec![Track { minf: false, ..h264() }, video(b"avc1", 640, 360, 10, &[0u8; 16])]).bytes());
    add("no-hdlr-then-video.mov", Movie::of(vec![Track { hdlr: false, ..h264() }, video(b"avc1", 640, 360, 10, &[0u8; 16])]).bytes());
    add("two-video.mov", Movie::of(vec![video(b"avc1", 1920, 1080, 10, &[0u8; 16]), video(b"hvc1", 640, 360, 20, &[0u8; 16])]).bytes());
    let good = Movie::of(vec![h264()]).bytes();
    add("truncated.mov", good.get(..good.len() - 40).unwrap_or_default().to_vec());
    add("garbage-box.mov", [&[0u8, 0, 0, 3][..], b"junk", &good].concat());
    add("ftyp-only.mp4", atom(b"ftyp", b"isom\0\0\0\0isom"));
    add("empty.mov", Vec::new());
    add("random.mkv", (0..4096u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect());
    add("ebml.mkv", [&[0x1A, 0x45, 0xDF, 0xA3][..], &[0x9F; 60]].concat());
    add("riff.avi", [&b"RIFF"[..], &1000u32.to_le_bytes(), b"AVI LIST", &[0u8; 100]].concat());
    add("dxv.mov", Movie::of(vec![video(b"DXD3", 1284, 724, 12, &dxv_packet())]).bytes());
    add("dxv-moov-first.mov", Movie { moov_first: true, ..Movie::of(vec![video(b"DXD3", 1920, 1080, 25, &dxv_packet())]) }.bytes());
    add("dxv-literal-dxv3.mov", Movie::of(vec![video(b"DXV3", 1920, 1080, 12, &dxv_packet())]).bytes());
    add("dxv-bad-packet.mov", Movie::of(vec![video(b"DXD3", 1920, 1080, 12, &[0xFF; 32])]).bytes());
    add("dxv-ts0.mov", Movie::of(vec![Track { timescale: 0, ..video(b"DXD3", 640, 360, 12, &dxv_packet()) }]).bytes());
    add("dxv-vfr.mov", Movie::of(vec![Track { stts: vec![(6, 1000), (6, 1001)], duration: 12_006, ..video(b"DXD3", 640, 360, 12, &dxv_packet()) }]).bytes());
    // `moov` first, the file cut inside the samples: the table lists samples past the end.
    let dxv = Movie { moov_first: true, ..Movie::of(vec![video(b"DXD3", 640, 360, 12, &dxv_packet())]) }.bytes();
    add("dxv-truncated.mov", dxv.get(..dxv.len() - 100).unwrap_or_default().to_vec());
    let hap = Movie { moov_first: true, ..Movie::of(vec![video(b"Hap1", 640, 360, 12, &hap_packet())]) }.bytes();
    add("hap-truncated.mov", hap.get(..hap.len() - 100).unwrap_or_default().to_vec());
    add("hap.mov", Movie::of(vec![video(b"Hap1", 1080, 720, 12, &hap_packet())]).bytes());
    add("hap-vfr.mov", Movie::of(vec![Track { stts: vec![(4, 1001), (4, 2002), (4, 1001)], ..video(b"HapY", 640, 360, 12, &hap_packet()) }]).bytes());
    add("hap-stts-short.mov", Movie::of(vec![Track { stts: vec![(5, 1001)], ..video(b"Hap5", 640, 360, 12, &hap_packet()) }]).bytes());
    add("hap-stts-zero-tail.mov", Movie::of(vec![Track { stts: vec![(12, 500), (0, 7)], ..video(b"HapM", 640, 360, 12, &hap_packet()) }]).bytes());
    add("hap-ts0.mov", Movie::of(vec![Track { timescale: 0, ..video(b"Hap1", 640, 360, 12, &hap_packet()) }]).bytes());
    add("hap-width0.mov", Movie::of(vec![Track { width: 0, ..video(b"Hap1", 640, 360, 12, &hap_packet()) }]).bytes());
    add("hap-one-frame.mov", Movie::of(vec![video(b"HapA", 320, 240, 1, &hap_packet())]).bytes());
    add("hap-after-audio.mov", Movie::of(vec![audio(20), video(b"Hap1", 640, 360, 12, &hap_packet())]).bytes());
    add("hap7.mov", Movie::of(vec![video(b"Hap7", 640, 360, 12, &hap_packet())]).bytes());
    add("hap-rot90.mov", Movie::of(vec![Track { matrix: ROT90, ..video(b"Hap1", 640, 360, 12, &hap_packet()) }]).bytes());
    out
}

/// A DXV3 packet with a valid header for a variant tag (`DXT1`, `DXT5`, `YCG6`, `YG10`, written little-endian).
pub fn dxv3_packet(tag: &[u8; 4]) -> Vec<u8> {
    let payload = vec![0x5Au8; 64];
    let mut le = *tag;
    le.reverse();
    [&le[..], &[4, 0, 1, 0], &(payload.len() as u32).to_le_bytes(), &payload].concat()
}

/// A legacy DXV (DXDI) packet: the payload size in the low 24 bits, type bits 0x80 (stored) and 0x40 (DXT5).
pub fn dxv_legacy_packet(alpha: bool) -> Vec<u8> {
    let payload = vec![0x5Au8; 64];
    let ty: u32 = 0x80 | if alpha { 0x40 } else { 0 };
    [&((ty << 24) | payload.len() as u32).to_le_bytes()[..], &payload].concat()
}

/// The codec cases (file name, bytes, the label the header gives): every DXV variant, every HAP FourCC, ProRes,
/// H.264, HEVC and the other named FourCCs, an unnamed FourCC, an audio track before the video, and files with no
/// QuickTime video track (no codec).
pub fn codec_cases() -> Vec<(String, Vec<u8>, &'static str)> {
    let mut out: Vec<(String, Vec<u8>, &'static str)> = Vec::new();
    let mut add = |name: &str, track: Track, label: &'static str| out.push((name.to_string(), Movie::of(vec![track]).bytes(), label));
    for (tag, label) in [(b"DXT1", "DXV3"), (b"DXT5", "DXV3 alpha"), (b"YCG6", "DXV3 HQ"), (b"YG10", "DXV3 HQ alpha")] {
        add(&format!("dxv3-{}.mov", String::from_utf8_lossy(tag).to_lowercase()), video(b"DXD3", 640, 360, 4, &dxv3_packet(tag)), label);
    }
    // A literal `DXV3` FourCC (Resolume writes `DXD3`) is not demuxed as DXV: the FourCC's name, as the preview shows.
    add("dxv3-literal.mov", video(b"DXV3", 640, 360, 4, &dxv3_packet(b"YCG6")), "DXV3");
    add("dxv3-dxd4.mov", video(b"DXD4", 640, 360, 4, &dxv3_packet(b"DXT5")), "DXV3 alpha");
    add("dxv1.mov", video(b"DXDI", 640, 360, 4, &dxv_legacy_packet(false)), "DXV1");
    add("dxv1-alpha.mov", video(b"DXDI", 640, 360, 4, &dxv_legacy_packet(true)), "DXV1 alpha");
    // A DXV track whose first packet states no variant: the FourCC's name.
    add("dxv-bad-packet.mov", video(b"DXD3", 640, 360, 4, &[0xFF; 8]), "DXV3");
    for (cc, label) in [
        (b"Hap1", "HAP"),
        (b"Hap5", "HAP Alpha"),
        (b"HapY", "HAP Q"),
        (b"HapM", "HAP Q Alpha"),
        (b"HapA", "HAP Alpha-only"),
        (b"Hap7", "HAP R"),
        (b"HapH", "HAP HDR"),
        (b"apch", "ProRes 422 HQ"),
        (b"apcn", "ProRes 422"),
        (b"apcs", "ProRes 422 LT"),
        (b"apco", "ProRes 422 Proxy"),
        (b"ap4h", "ProRes 4444"),
        (b"ap4x", "ProRes 4444 XQ"),
        (b"avc1", "H.264"),
        (b"avc3", "H.264"),
        (b"hvc1", "HEVC"),
        (b"hev1", "HEVC"),
        (b"av01", "AV1"),
        (b"vp09", "VP9"),
        (b"mp4v", "MPEG-4"),
        (b"jpeg", "Motion JPEG"),
        (b"rle ", "QuickTime Animation"),
        (b"png ", "PNG"),
        (b"CFHD", "CineForm"),
        (b"xyzw", "xyzw"),
    ] {
        let packet = if cc.starts_with(b"Hap") { hap_packet() } else { vec![0u8; 16] };
        add(&format!("{}.mov", String::from_utf8_lossy(cc).trim()), video(cc, 640, 360, 4, &packet), label);
    }
    // MaCrate 0.18.2: a DNx track by its first frame's compression ID (writers file DNxHR under AVdn too), else by
    // its FourCC (DXVKit Plus 0.17.0).
    add("dnxhr-as-avdn.mov", video(b"AVdn", 1920, 1080, 4, &vc3_frame(0x03, 1272)), "DNxHR");
    add("dnxhd-as-avdh.mov", video(b"AVdh", 1920, 1080, 4, &vc3_frame(0x01, 1237)), "DNxHD");
    add("dnxhd.mov", video(b"AVdn", 1920, 1080, 4, &vc3_frame(0x01, 1237)), "DNxHD");
    add("dnx-no-id.mov", video(b"AVdn", 1920, 1080, 4, &[0u8; 16]), "DNxHD");
    out.push(("audio-then-hap.mov".into(), Movie::of(vec![audio(20), video(b"HapY", 640, 360, 4, &hap_packet())]).bytes(), "HAP Q"));
    out.push(("audio-only.mov".into(), Movie::of(vec![audio(20)]).bytes(), ""));
    out.push(("riff.avi".into(), [&b"RIFF"[..], &1000u32.to_le_bytes(), b"AVI LIST", &[0u8; 100]].concat(), ""));
    out.push(("ebml.mkv".into(), [&[0x1A, 0x45, 0xDF, 0xA3][..], &[0x9F; 60]].concat(), ""));
    out.push(("empty.mov".into(), Vec::new(), ""));
    // MaCrate 0.18.1: Matroska / WebM, AVI and MXF name their codec in their headers (DXVKit Plus 0.16.0).
    let bih = |cc: &[u8; 4]| [&40u32.to_le_bytes()[..], &[0u8; 12], cc, &[0u8; 20]].concat();
    for (name, doctype, id, private, label) in [
        ("vp9.webm", "webm", "V_VP9", Vec::new(), "VP9"),
        ("av1.webm", "webm", "V_AV1", Vec::new(), "AV1"),
        ("vp8.webm", "webm", "V_VP8", Vec::new(), "VP8"),
        ("h264.mkv", "matroska", "V_MPEG4/ISO/AVC", Vec::new(), "H.264"),
        ("hevc.mkv", "matroska", "V_MPEGH/ISO/HEVC", Vec::new(), "HEVC"),
        ("prores.mkv", "matroska", "V_PRORES", b"apch".to_vec(), "ProRes 422 HQ"),
        ("hap.mkv", "matroska", "V_MS/VFW/FOURCC", bih(b"Hap1"), "HAP"),
        ("unknown-id.mkv", "matroska", "V_SOMETHING/NEW", Vec::new(), ""),
    ] {
        out.push((name.into(), mkv(doctype, id, &private), label));
    }
    for (name, cc, label) in [
        ("h264.avi", b"H264", "H.264"),
        ("mjpeg.avi", b"MJPG", "Motion JPEG"),
        ("xvid.avi", b"XVID", "MPEG-4"),
        ("hapq.avi", b"HapY", "HAP Q"),
        ("dnxhd.avi", b"AVdn", "DNxHD"),
        ("unknown.avi", b"ZZZZ", ""),
    ] {
        out.push((name.into(), avi(cc), label));
    }
    let label = |item: [u8; 4]| [0x06, 0x0E, 0x2B, 0x34, 0x04, 0x01, 0x01, 0x0D, 0x04, 0x01, 0x02, 0x02, item[0], item[1], item[2], item[3]];
    for (name, item, want) in [
        ("dnxhd.mxf", [0x71, 0x01, 0, 0], "DNxHD"),
        ("dnxhr.mxf", [0x71, 0x24, 0, 0], "DNxHR"),
        ("xdcam.mxf", [0x01, 0x04, 0x03, 0], "MPEG-2"),
        ("avc-intra.mxf", [0x01, 0x32, 0x21, 0x01], "H.264"),
        ("prores.mxf", [0x03, 0x06, 0x05, 0], "ProRes 4444"),
        ("unknown.mxf", [0x7E, 0x01, 0, 0], ""),
    ] {
        out.push((name.into(), mxf(&label(item)), want));
    }
    out
}

// MARK: - Matroska, AVI and MXF headers (RFC 8794 / RFC 9559, Microsoft's AVI RIFF reference, SMPTE ST 377-1)

fn ebml(id: u32, body: &[u8]) -> Vec<u8> {
    let mut v: Vec<u8> = id.to_be_bytes().iter().copied().skip_while(|&b| b == 0).collect();
    v.push(0x01);
    v.extend_from_slice(&(body.len() as u64).to_be_bytes()[1..]);
    v.extend_from_slice(body);
    v
}

/// A Matroska file with one video track (and an audio track before it).
pub fn mkv(doctype: &str, codec_id: &str, private: &[u8]) -> Vec<u8> {
    let header = ebml(0x1A45_DFA3, &ebml(0x4282, doctype.as_bytes()));
    let audio = ebml(0xAE, &[ebml(0x83, &[2]), ebml(0x86, b"A_OPUS")].concat());
    let mut video = [ebml(0x83, &[1]), ebml(0x86, codec_id.as_bytes())].concat();
    if !private.is_empty() {
        video.extend(ebml(0x63A2, private));
    }
    let tracks = ebml(0x1654_AE6B, &[audio, ebml(0xAE, &video)].concat());
    let cluster = ebml(0x1F43_B675, &ebml(0xE7, &[0]));
    [header, ebml(0x1853_8067, &[tracks, cluster].concat())].concat()
}

fn riff(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = id.to_vec();
    v.extend((body.len() as u32).to_le_bytes());
    v.extend_from_slice(body);
    if body.len() % 2 == 1 {
        v.push(0);
    }
    v
}

/// An AVI file with one video stream whose `biCompression` is `fourcc`.
pub fn avi(fourcc: &[u8; 4]) -> Vec<u8> {
    let strh = [&b"vids"[..], fourcc, &[0u8; 48]].concat();
    let strf = [&40u32.to_le_bytes()[..], &[0u8; 12], fourcc, &[0u8; 20]].concat();
    let strl = riff(b"LIST", &[&b"strl"[..], &riff(b"strh", &strh), &riff(b"strf", &strf)].concat());
    let hdrl = riff(b"LIST", &[&b"hdrl"[..], &riff(b"avih", &[0u8; 56]), &strl].concat());
    riff(b"RIFF", &[&b"AVI "[..], &hdrl, &riff(b"LIST", b"movi")].concat())
}

fn klv(key: [u8; 16], value: &[u8]) -> Vec<u8> {
    let n = value.len() as u32;
    [&key[..], &[0x83, (n >> 16) as u8, (n >> 8) as u8, n as u8], value].concat()
}

/// An MXF file whose CDCI descriptor's picture essence coding is `coding`.
pub fn mxf(coding: &[u8; 16]) -> Vec<u8> {
    let mut set = [&0x3C0Au16.to_be_bytes()[..], &16u16.to_be_bytes(), &[0x28; 16]].concat();
    set.extend([&0x3201u16.to_be_bytes()[..], &16u16.to_be_bytes(), coding].concat());
    let cdci = klv([0x06, 0x0E, 0x2B, 0x34, 0x02, 0x53, 0x01, 0x01, 0x0D, 0x01, 0x01, 0x01, 0x01, 0x01, 0x28, 0x00], &set);
    let primer = klv([0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x05, 0x01, 0x00], &[0, 0, 0, 0, 0, 0, 0, 18]);
    let metadata = [primer, cdci].concat();
    let mut pack = vec![0u8; 88];
    pack[1] = 1;
    pack[3] = 3;
    pack[32..40].copy_from_slice(&(metadata.len() as u64).to_be_bytes());
    let partition = klv([0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x02, 0x04, 0x00], &pack);
    [partition, metadata].concat()
}

/// The start of a VC-3 frame: the header prefix, the compression ID at 0x28 (SMPTE registry IDs).
pub fn vc3_frame(prefix5: u8, cid: u32) -> Vec<u8> {
    let mut f = vec![0x00, 0x00, 0x02, 0x80, prefix5];
    f.resize(0x28, 0);
    f.extend(cid.to_be_bytes());
    f.resize(0x80, 0);
    f
}

// MARK: - Length, rate and size of Matroska, AVI and MXF headers (MaCrate 0.18.2)

/// A Matroska file whose Segment states `duration_ms` (TimestampScale 1 ms; `None`: no Duration) and whose video
/// track states `default_duration_ns` (`None`: none) and `width` × `height`.
pub fn mkv_timed(doctype: &str, codec_id: &str, duration_ms: Option<f64>, default_duration_ns: Option<u64>, width: u64, height: u64) -> Vec<u8> {
    let header = ebml(0x1A45_DFA3, &ebml(0x4282, doctype.as_bytes()));
    let mut info = ebml(0x2A_D7B1, &1_000_000u64.to_be_bytes());
    if let Some(d) = duration_ms {
        info.extend(ebml(0x4489, &d.to_be_bytes()));
    }
    let mut video = [ebml(0x83, &[1]), ebml(0x86, codec_id.as_bytes())].concat();
    if let Some(ns) = default_duration_ns {
        video.extend(ebml(0x23_E383, &ns.to_be_bytes()));
    }
    video.extend(ebml(0xE0, &[ebml(0xB0, &width.to_be_bytes()), ebml(0xBA, &height.to_be_bytes())].concat()));
    let tracks = ebml(0x1654_AE6B, &ebml(0xAE, &video));
    let cluster = ebml(0x1F43_B675, &ebml(0xE7, &[0]));
    [header, ebml(0x1853_8067, &[ebml(0x1549_A966, &info), tracks, cluster].concat())].concat()
}

/// An AVI file whose video stream states `dwScale`, `dwRate`, `dwLength` and a `width` × `height` format; `movi`
/// holds `length` empty frame chunks.
pub fn avi_timed(fourcc: &[u8; 4], scale: u32, rate: u32, length: u32, width: i32, height: i32) -> Vec<u8> {
    let strh = [&b"vids"[..], fourcc, &[0u8; 12], &scale.to_le_bytes(), &rate.to_le_bytes(), &0u32.to_le_bytes(), &length.to_le_bytes(), &[0u8; 20]].concat();
    let strf = [&40u32.to_le_bytes()[..], &width.to_le_bytes(), &height.to_le_bytes(), &[0u8; 4], fourcc, &[0u8; 20]].concat();
    let strl = riff(b"LIST", &[&b"strl"[..], &riff(b"strh", &strh), &riff(b"strf", &strf)].concat());
    let hdrl = riff(b"LIST", &[&b"hdrl"[..], &riff(b"avih", &[0u8; 56]), &strl].concat());
    let frames: Vec<u8> = (0..length).flat_map(|_| riff(b"00dc", &[])).collect();
    riff(b"RIFF", &[&b"AVI "[..], &hdrl, &riff(b"LIST", &[&b"movi"[..], &frames].concat())].concat())
}

/// An MXF file: a CDCI descriptor (`coding`, sample rate `rate`, displayed `width` × `height`) and a material package
/// whose picture track lasts `length` edit units at `rate`.
pub fn mxf_timed(coding: &[u8; 16], rate: (i32, i32), length: i64, width: u32, height: u32) -> Vec<u8> {
    let local = |tag: u16, v: &[u8]| [&tag.to_be_bytes()[..], &(v.len() as u16).to_be_bytes(), v].concat();
    let key = |kind: u8| [0x06, 0x0E, 0x2B, 0x34, 0x02, 0x53, 0x01, 0x01, 0x0D, 0x01, 0x01, 0x01, 0x01, 0x01, kind, 0x00];
    let rational = [rate.0.to_be_bytes(), rate.1.to_be_bytes()].concat();
    let cdci = [
        local(0x3C0A, &[0x28; 16]),
        local(0x3001, &rational),
        local(0x3209, &width.to_be_bytes()),
        local(0x3208, &height.to_be_bytes()),
        local(0x3201, coding),
    ]
    .concat();
    let picture = [0x06, 0x0E, 0x2B, 0x34, 0x04, 0x01, 0x01, 0x01, 0x01, 0x03, 0x02, 0x02, 0x01, 0x00, 0x00, 0x00];
    let sequence = [local(0x3C0A, &[0xC0; 16]), local(0x0201, &picture), local(0x0202, &length.to_be_bytes())].concat();
    let track = [local(0x3C0A, &[0xB0; 16]), local(0x4B01, &rational), local(0x4803, &[0xC0; 16])].concat();
    let package = [local(0x3C0A, &[0xA0; 16]), local(0x4403, &[&1u32.to_be_bytes()[..], &16u32.to_be_bytes(), &[0xB0; 16]].concat())].concat();
    let primer = klv([0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x05, 0x01, 0x00], &[0, 0, 0, 0, 0, 0, 0, 18]);
    let metadata = [primer, klv(key(0x28), &cdci), klv(key(0x0F), &sequence), klv(key(0x3B), &track), klv(key(0x36), &package)].concat();
    let mut pack = vec![0u8; 88];
    pack[1] = 1;
    pack[3] = 3;
    pack[32..40].copy_from_slice(&(metadata.len() as u64).to_be_bytes());
    let partition = klv([0x06, 0x0E, 0x2B, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0D, 0x01, 0x02, 0x01, 0x01, 0x02, 0x04, 0x00], &pack);
    [partition, metadata].concat()
}

/// (file name, bytes, codec label, duration, rate, size) for files whose headers state their length, rate and size,
/// and files that state less (MaCrate 0.18.2).
#[allow(clippy::type_complexity)]
pub fn timed_cases() -> Vec<(String, Vec<u8>, &'static str, Option<f64>, Option<f64>, Option<(u32, u32)>)> {
    let dnxhr = [0x06, 0x0E, 0x2B, 0x34, 0x04, 0x01, 0x01, 0x0D, 0x04, 0x01, 0x02, 0x02, 0x71, 0x26, 0x00, 0x00];
    vec![
        (
            "h264-2997.mkv".into(),
            mkv_timed("matroska", "V_MPEG4/ISO/AVC", Some(2502.0), Some(33_366_667), 1920, 1080),
            "H.264",
            Some(2.502),
            Some(1e9 / 33_366_667.0),
            Some((1920, 1080)),
        ),
        ("vp9-25.webm".into(), mkv_timed("webm", "V_VP9", Some(1708.0), Some(40_000_000), 1000, 562), "VP9", Some(1.708), Some(25.0), Some((1000, 562))),
        ("live.webm".into(), mkv_timed("webm", "V_VP8", None, None, 640, 360), "VP8", None, None, Some((640, 360))),
        ("mjpeg-60.avi".into(), avi_timed(b"MJPG", 1, 60, 120, 800, -600), "Motion JPEG", Some(2.0), Some(60.0), Some((800, 600))),
        ("h264-2997.avi".into(), avi_timed(b"H264", 1001, 30000, 45, 1920, 1080), "H.264", Some(1.5015), Some(30000.0 / 1001.0), Some((1920, 1080))),
        ("dnxhr-50.mxf".into(), mxf_timed(&dnxhr, (50, 1), 75, 1920, 1080), "DNxHR", Some(1.5), Some(50.0), Some((1920, 1080))),
    ]
}

/// Write every case into `dir` (created).
pub fn write(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for (name, bytes) in cases() {
        std::fs::write(dir.join(name), bytes)?;
    }
    Ok(())
}
