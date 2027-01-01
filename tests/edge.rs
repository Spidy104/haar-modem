use haar_modem::choose::{Air, Protection, Study, fades, loss, strengths};
use haar_modem::codec::{Layer, Packet, Picture, STEPS, SYMBOLS, Sender, TABLES, Tables};
use haar_modem::coding::{Decoder, LANES, Rate, Stream, crc16, encode, scramble, soften};
use haar_modem::fetch::{Error, Failure, Item, Job, Outcome, curl_command, fetch_one, run_curl, validate};
use haar_modem::flate::{adler32, crc32, crc32_portable, inflate};
use haar_modem::image::{Image, PATTERNS, Pattern, synthetic};
use haar_modem::modem::{
    BLOCK_BITS, JOB_BITS, LEVEL, Link, add_noise, count_errors, demodulate, modulate, noise_level, tail_probability,
};
use haar_modem::packet::{Code, HEADER_AT, Header, Lost, PAYLOAD_AT, PREAMBLE, Plan, Receiver, send};
use haar_modem::rng::{BLOCK, Noise, Rng, normal};
use haar_modem::sha256::{Sha256, hex};
use haar_modem::sync::{Burst, add_burst, fits, listen};
use haar_modem::wave::{DELAY, Matched, SAMPLES, Shaper, TAPS, pulse};
use haar_modem::zip::members;
use std::fs;
use std::path::PathBuf;

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn sha256_standard_vectors_and_block_boundaries() {
    assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hex(b"abc"), ABC);
    assert_eq!(
        hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    if !cfg!(miri) {
        let million = vec![b'a'; 1_000_000];
        let mut safe = Sha256::portable();
        safe.update(&million);
        for got in [hex(&million), safe.finish()] {
            assert_eq!(got, "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
        }
    }
    let data = [0x5A; 130];
    for len in [54, 55, 56, 63, 64, 65, 119, 120, 128] {
        for cut in [0, 1, 55, 63, 64, len] {
            let cut = cut.min(len);
            let mut h = Sha256::default();
            h.update(&data[..cut]);
            h.update(&[]);
            h.update(&data[cut..len]);
            let mut safe = Sha256::portable();
            safe.update(&data[..len]);
            assert_eq!(h.finish(), safe.finish(), "length {len}, cut {cut}");
        }
    }
}

#[test]
fn rng_matches_the_published_sequence() {
    let mut r = Rng::from_state([1, 2, 3, 4]);
    let got: [u64; 6] = core::array::from_fn(|_| r.next());
    assert_eq!(
        got,
        [41_943_041, 58_720_359, 3_588_806_011_781_223, 3_591_011_842_654_386, 9_228_616_714_210_784_205, 9_973_669_472_204_895_162]
    );
}

#[test]
fn noise_survives_the_extreme_words() {
    assert!((normal(0) - 6.2303).abs() < 1e-3 && (normal(1 << 31) + 6.2303).abs() < 1e-3);
    assert!(normal(0x7FFF_FFFF).abs() < 1e-5 && normal(u32::MAX).abs() < 1e-5);
    for edge in (1..31).map(|k| 1u32 << k) {
        let (before, at, after) = (normal(edge - 1), normal(edge), normal(edge + 1));
        assert!(before >= at - 1e-5 && at >= after - 1e-5, "{edge:#x}: {before} {at} {after}");
        let exact = f64::from(edge | 1) / 4_294_967_296.0;
        assert!((tail_probability(f64::from(at)) / exact - 1.0).abs() < 1e-4, "{edge:#x}");
    }
}

#[test]
fn noise_is_identical_on_every_path_and_length() {
    let bits = |x: &[f32]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    if cfg!(target_feature = "avx512f") {
        assert!(Noise::new(0, 0).is_wide());
    }
    let mut whole = vec![0.0; 4 * BLOCK];
    Noise::new(9, 1).fill(&mut whole);
    for len in [0, 1, BLOCK - 1, BLOCK, BLOCK + 1, 3 * BLOCK + 7] {
        let (mut a, mut b) = (vec![0.0; len], vec![0.0; len]);
        Noise::new(9, 1).fill(&mut a);
        Noise::portable(9, 1).fill(&mut b);
        assert_eq!(bits(&a), bits(&b), "length {len}");
        assert_eq!(bits(&a), bits(&whole[..len]), "length {len}");
    }
    let mut other = vec![0.0; BLOCK];
    Noise::new(9, 2).fill(&mut other);
    assert_ne!(bits(&other), bits(&whole[..BLOCK]));
}

#[test]
fn pgm_rejects_hostile_files() {
    let good = Image::new(2, 1, vec![10, 35]).unwrap();
    assert_eq!(Image::from_pgm(b"P5 # note\n#more\n2 1\n255\n\x0a#"), Some(good));
    let bad: [&[u8]; 14] = [
        b"",
        b"P5",
        b"P2 1 1 255\n0",
        b"P5 1 1 255",
        b"P5 1 1 255\n",
        b"P5 1 1 255\nab",
        b"P5 0 1 255\n",
        b"P5 1 1 65535\naa",
        b"P5 -1 1 255\na",
        b"P52 1 255\nab",
        b"P5 1 1 255#a",
        b"P5 18446744073709551615 2 255\na",
        b"P5 99999999999999999999 1 255\na",
        b"P5 #never ends",
    ];
    for file in bad {
        assert_eq!(Image::from_pgm(file), None, "{:?}", String::from_utf8_lossy(file));
    }
    assert!(Image::new(usize::MAX, 2, vec![]).is_none());
}

#[test]
fn synthetic_images_never_change() {
    let side = if cfg!(miri) { 33 } else { 256 };
    let mut all = Sha256::default();
    for (_, p) in PATTERNS {
        for (w, h) in [(1, 1), (1, 70), (33, 1)] {
            assert_eq!(synthetic(p, w, h).unwrap().pixels().len(), w * h);
        }
        all.update(synthetic(p, side, side).unwrap().pixels());
    }
    assert!(synthetic(Pattern::Flat, 0, 5).is_none() && synthetic(Pattern::Flat, usize::MAX, 2).is_none());
    if !cfg!(miri) {
        assert_eq!(all.finish(), "58003dfa27b32dc5c3fb70bd996b2b3c4168b1129439f1d3602f901ce6785da9");
    }
}

fn unhex(lines: &[&str]) -> Vec<u8> {
    let digits: Vec<u8> = lines.concat().bytes().map(|b| char::from(b).to_digit(16).unwrap().try_into().unwrap()).collect();
    digits.chunks(2).map(|d| d[0] * 16 + d[1]).collect()
}

const LONG_CODES: &[&str] = &[
    "edfd01902449922449020000000000000000000000000000000000000000000000000000000000000000128b9a4756cf1e00000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "000000000000000000000000000000000000000000000000003c00000000000000000000000000c023b1a87964f5ecfd0300000000000068",
    "f7bedfdfbffffef77fffefffd3ee7dbfbf7ffffdeffffedfffa7ddfb7e7ffffefbdffffdbfff4fbbf7fdfefefdf7bffffb7fff9f76effbfd",
    "fdfbef7ffff7fffe3feddef7fbfbf7dffffeeffffd7fdabdeff7f7efbffffddffffbffb47bdfefefdf7ffffbbffff7ff69f7bedfdfbffffe",
    "f77fffefffd3ee7dbfbf7ffffdeffffedfffa7ddfb7e7ffffefbdffffdbfff4fbbf7fdfefefdf7bffffb7fff9f76effbfdfdfbef7ffff7ff",
    "fe3feddef7fbfbf7dffffeeffffd7fffffff5ff1fffdff00",
];

const PNG: &[&str] = &[
    "89504e470d0a1a0a0000000d4948445200000006000000050802000000e93a0ab10000000374455874610062dc49a23b0000001449444154",
    "78da015f00a0ff00c811c84f22119411c8588611f64282c50000005649444154c863c8be1111017fc88f1a49822f00b71fb7bc42498de89e",
    "53025400397800b76bb7b1c20089e8b796b7f5ad035f64315c5c1a4b0028100000b249899eb70004004a3300550033611be037a6aa005a00",
    "b75ef4b323621d6eccc30000000049454e44ae426082",
];

const ZIP: &[&str] = &[
    "504b030414000000000000002100cf622019050000000500000005000000612e747874706c61696e504b03041400000008000000210081f8",
    "5fcd100000004b00000005000000622e70676d0b3055b050b050303235e562a7100000504b0102140014000000000000002100cf62201905",
    "00000005000000050000000000000000000000800100000000612e747874504b010214001400000008000000210081f85fcd100000004b00",
    "0000050000000000000000000000800128000000622e70676d504b05060000000002000200660000005b0000000000",
];

#[test]
fn checksums_match_published_values_at_every_fold_boundary() {
    assert_eq!((crc32(b"123456789"), crc32(b"")), (0xCBF4_3926, 0));
    assert_eq!((adler32(b"Wikipedia"), adler32(b"")), (0x11E6_0398, 1));
    let data: Vec<u8> = (0..=255).collect();
    for len in [1, 15, 16, 17, 63, 64, 65, 127, 128, 129, 255, 256] {
        assert_eq!(crc32(&data[..len]), crc32_portable(&data[..len]), "length {len}");
    }
    if !cfg!(miri) {
        let worst = vec![255; 1_000_000];
        let slow = worst.iter().fold((1, 0), |(a, b), &x| ((a + u32::from(x)) % 65_521, (b + a + u32::from(x)) % 65_521));
        assert_eq!(adler32(&worst), (slow.1 << 16) | slow.0);
    }
}

#[test]
fn inflate_handles_the_longest_codes_and_rejects_every_truncation() {
    let file = unhex(LONG_CODES);
    let mut out = vec![0; 455];
    assert_eq!(inflate(&file, &mut out), Some(file.len()));
    assert_eq!(hex(&out), "c854e4babceac6e8728f6c314c9a6b1f1445ba2912481dd2f0a43c9f4b742751");
    assert!(inflate(&file, &mut vec![0; 454]).is_none() && inflate(&file, &mut vec![0; 456]).is_none());
    let step = if cfg!(miri) { 40 } else { 1 };
    for len in (0..file.len()).step_by(step) {
        assert!(inflate(&file[..len], &mut out).is_none(), "cut at {len}");
    }
}

#[test]
fn inflate_rejects_malformed_blocks() {
    let mut two = [0; 2];
    assert_eq!(inflate(&[1, 2, 0, 0xFD, 0xFF, 7, 8, 9], &mut two), Some(7));
    assert_eq!(two, [7, 8]);
    assert_eq!(inflate(&[0, 0, 0, 0xFF, 0xFF, 3, 0], &mut []), Some(7));
    let bad: [(&str, &[u8]); 7] = [
        ("empty", &[]),
        ("reserved block type", &[7, 0, 0]),
        ("stored length check", &[1, 2, 0, 0xFD, 0xFE, 7, 8]),
        ("stored data missing", &[1, 2, 0, 0xFD, 0xFF, 7]),
        ("copy from before the start", &[3, 2, 0]),
        ("too many symbols", &[0xFD, 0, 0, 0, 0, 0]),
        ("repeat with nothing before it", &[5, 0, 0x0E, 0, 0, 0, 0, 0]),
    ];
    for (why, file) in bad {
        for size in [0, 2, 3, 300] {
            assert_eq!(inflate(file, &mut vec![0; size]), None, "{why}, {size} bytes");
        }
    }
}

#[test]
fn png_uses_every_filter_and_catches_every_flipped_bit() {
    let file = unhex(PNG);
    let gray = vec![93, 46, 77, 107, 141, 69, 172, 58, 93, 202, 24, 119, 203, 38, 146, 169, 142, 158, 194, 200, 200, 189, 21, 17, 93, 143, 218, 217, 82, 200];
    assert_eq!(Image::open(&file), Image::new(6, 5, gray));
    let step = if cfg!(miri) { 97 } else { 1 };
    for bit in (0..8 * file.len()).step_by(step) {
        let mut bad = file.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        assert_eq!(Image::open(&bad), None, "bit {bit}");
    }
    for len in (0..file.len()).step_by(step) {
        assert_eq!(Image::open(&file[..len]), None, "cut at {len}");
    }
    let mut huge = file;
    huge[16..24].fill(0x7F);
    let sum = crc32(&huge[12..29]).to_be_bytes();
    huge[29..33].copy_from_slice(&sum);
    assert_eq!(Image::open(&huge), None);
}

#[test]
fn our_own_png_files_come_back_exactly() {
    let big = if cfg!(miri) { (40, 3) } else { (255, 257) };
    for (width, height) in [(1, 1), (1, 9), (9, 1), (254, 1), big, (big.0 + 1, big.1)] {
        let image = synthetic(Pattern::White, width, height).unwrap();
        assert_eq!(Image::open(&image.to_png()), Some(image), "{width}x{height}");
    }
}

#[test]
fn tiff_rejects_what_it_cannot_read() {
    let tags = [(256, 2), (257, 1), (258, 8), (259, 1), (262, 1), (273, 106), (277, 1), (279, 2)];
    let build = |change: Option<(usize, u32)>| {
        let mut file = b"MM\0*\0\0\0\x08\0\x08".to_vec();
        for (i, (tag, value)) in tags.into_iter().enumerate() {
            let value = change.filter(|c| c.0 == i).map_or(value, |c| c.1);
            file.extend([tag, 4, 0, 1].into_iter().flat_map(u16::to_be_bytes));
            file.extend(value.to_be_bytes());
        }
        file.resize(106, 0);
        file.extend([10, 20]);
        file
    };
    assert_eq!(Image::open(&build(None)), Image::new(2, 1, vec![10, 20]));
    for (i, (tag, _)) in tags.into_iter().enumerate() {
        for value in [107, 1_000, u32::MAX] {
            assert_eq!(Image::open(&build(Some((i, value)))), None, "tag {tag} = {value}");
        }
    }
    let file = build(None);
    for len in 0..file.len() {
        assert_eq!(Image::open(&file[..len]), None, "cut at {len}");
    }
}

#[test]
fn zip_reads_both_methods_and_survives_damage() {
    let file = unhex(ZIP);
    let list = members(&file).unwrap();
    let names: Vec<&str> = list.iter().map(|m| m.name).collect();
    assert_eq!(names, ["a.txt", "b.pgm"]);
    assert_eq!(list[0].read().unwrap(), b"plain");
    assert_eq!(Image::open(&list[1].read().unwrap()), Image::new(8, 8, vec![7; 64]));
    let step = if cfg!(miri) { 97 } else { 1 };
    for bit in (0..8 * file.len()).step_by(step) {
        let mut bad = file.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        for member in members(&bad).unwrap_or_default() {
            if let Some(bytes) = member.read() {
                assert!(bytes == b"plain" || bytes.starts_with(b"P5 8 8 255\n\x07"), "bit {bit}");
            }
        }
    }
    let central = file.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    let mut bomb = file.clone();
    bomb[central + 24..central + 28].fill(0xFF);
    assert_eq!(members(&bomb).unwrap()[1].read(), None);
    let mut locked = file;
    locked[central + 8] |= 1;
    assert!(members(&locked).is_none() && members(b"").is_none() && members(b"PK\x05\x06").is_none());
}

#[test]
fn modem_maps_bits_exactly_and_never_panics_on_odd_values() {
    let bytes: Vec<u8> = (0..=255).collect();
    let (mut signal, mut got) = (vec![0.0; 2048], vec![0; 256]);
    modulate(&bytes, &mut signal);
    assert_eq!(signal[8 * 0b10..][..4], [LEVEL, -LEVEL, LEVEL, LEVEL]);
    assert!(signal.as_chunks::<2>().0.iter().all(|[i, q]| (i * i + q * q - 1.0).abs() < 1e-6));
    demodulate(&signal, &mut got);
    assert_eq!(got, bytes);
    demodulate(&[0.0, -0.0, f32::INFINITY, f32::NEG_INFINITY, f32::MIN_POSITIVE, -1e-45, f32::MAX, f32::MIN], &mut got[..1]);
    assert_eq!(got[0], 0b1010_1010);
    modulate(&[], &mut []);
    demodulate(&[], &mut []);
    assert!(noise_level(f64::INFINITY) == 0.0 && (noise_level(0.0) - LEVEL).abs() < 1e-7);
}

#[test]
fn tail_probability_matches_published_values() {
    let known = [
        (0.0, 0.5),
        (1.0, 0.158_655_253_931_457),
        (-1.0, 0.841_344_746_068_543),
        (3.0, 1.349_898_031_630_09e-3),
        (-3.0, 0.998_650_101_968_37),
        (10.0, 7.619_853_024_160_53e-24),
    ];
    let (below, above) = (tail_probability(2.0 - 1e-12), tail_probability(2.0));
    assert!((below / above - 1.0).abs() < 1e-11, "the two formulas must meet");
    for (x, want) in known {
        assert!((tail_probability(x) / want - 1.0).abs() < 1e-12, "{x}");
    }
}

#[test]
#[cfg_attr(miri, ignore = "four million bits is too slow")]
fn fast_error_counter_equals_the_real_link() {
    let levels = [0.0, noise_level(3.0), noise_level(9.0), 1e9];
    let (mut noise, mut data) = (Noise::new(1, 0), Rng::new(2, 0));
    let (mut sent, mut drawn, mut got) = ([0.0; BLOCK_BITS], [0.0; BLOCK_BITS], [0u8; BLOCK_BITS / 8]);
    let mut want = [0u64; 4];
    for block in 0..=JOB_BITS / u64::try_from(BLOCK_BITS).unwrap() {
        let bytes: Vec<u8> = (0..BLOCK_BITS / 64).flat_map(|_| data.next().to_le_bytes()).collect();
        modulate(&bytes, &mut sent);
        noise.fill(&mut drawn);
        if block == 0 {
            continue;
        }
        for (level, want) in levels.iter().zip(&mut want) {
            let mut received = sent;
            add_noise(&mut received, &drawn, *level);
            demodulate(&received, &mut got);
            *want += got.iter().zip(&bytes).map(|(a, b)| u64::from((a ^ b).count_ones())).sum::<u64>();
        }
    }
    assert_eq!(want[0], 0);
    for link in [Link::Symbols, Link::Waveform] {
        assert_eq!(count_errors(link, &levels, 5, 1), count_errors(link, &levels, 5, 16));
        assert_eq!(count_errors(link, &levels, 0, 4), [0; 4]);
    }
    assert_eq!(count_errors(Link::Symbols, &levels, 1, 1), want);
}

#[test]
#[cfg_attr(miri, ignore = "four million bits is too slow")]
fn filtering_signal_and_noise_apart_equals_the_real_waveform_link() {
    const BYTES: usize = BLOCK_BITS / 8;
    let levels = [0.0, noise_level(3.0), noise_level(9.0)];
    let fast = count_errors(Link::Waveform, &levels, 1, 1);
    for (level, fast) in levels.into_iter().zip(fast) {
        let (mut noise, mut data) = (Noise::new(1, 0), Rng::new(2, 0));
        let (mut shaper, mut matched) = (Shaper::new(), Matched::new());
        let (mut samples, mut drawn) = (vec![0.0; SAMPLES * BLOCK_BITS], vec![0.0; SAMPLES * BLOCK_BITS]);
        let (mut symbols, mut got, mut late) = ([0.0; BLOCK_BITS], [0u8; BYTES], vec![0u8; DELAY / 4]);
        let mut errors = 0;
        for block in 0..=JOB_BITS / u64::try_from(BLOCK_BITS).unwrap() {
            let bytes: Vec<u8> = (0..BYTES / 8).flat_map(|_| data.next().to_le_bytes()).collect();
            shaper.shape(&bytes, &mut samples);
            noise.fill(&mut drawn);
            add_noise(&mut samples, &drawn, level);
            matched.receive(&samples, &mut symbols);
            demodulate(&symbols, &mut got);
            late.extend(bytes);
            let wrong = got.iter().zip(late.drain(..BYTES)).map(|(a, b)| u64::from((a ^ b).count_ones())).sum::<u64>();
            errors += if block == 0 { 0 } else { wrong };
        }
        assert_eq!(errors, fast, "noise level {level}");
    }
}

#[test]
fn pulse_is_symmetric_with_unit_energy_and_little_leakage() {
    let h = pulse();
    let overlap = |lag: usize| h[lag..].iter().zip(&h).map(|(a, b)| a * b).sum::<f64>();
    assert!((overlap(0) - 1.0).abs() < 1e-14);
    assert!(h.iter().zip(h.iter().rev()).all(|(a, b)| a.to_bits() == b.to_bits()));
    let leak = 2.0 * (1..=DELAY).map(|k| overlap(k * SAMPLES).powi(2)).sum::<f64>();
    assert!(leak < 1.26e-6, "{leak}");
}

#[test]
fn both_filters_equal_plain_convolution_however_they_are_cut_up() {
    let (h, count) = (pulse(), if cfg!(miri) { 66 } else { 300 });
    let pieces: &[usize] = if cfg!(miri) { &[66, 40] } else { &[300, 64, 65, 8, 1] };
    let mut r = Rng::new(3, 3);
    let bytes: Vec<u8> = (0..count).map(|_| r.next().to_le_bytes()[0]).collect();
    let mut sent = vec![LEVEL; 2 * DELAY];
    sent.resize(2 * DELAY + 8 * count, 0.0);
    modulate(&bytes, &mut sent[2 * DELAY..]);
    let mut want = vec![0.0f64; 32 * count];
    for (n, want) in want.iter_mut().enumerate() {
        let (at, rail) = (n / 2, n % 2);
        for (i, tap) in h.iter().enumerate().skip(at % SAMPLES).step_by(SAMPLES) {
            let symbol = at / SAMPLES + DELAY - i / SAMPLES;
            *want += tap * f64::from(sent[2 * symbol + rail]);
        }
    }
    let mut late = vec![0.0f64; 2 * (TAPS - 1)];
    late.extend(&want);
    let direct = |k: usize| (0..TAPS).map(|i| h[i] * late[8 * (k / 2) + 2 * i + k % 2]).sum::<f64>();
    let bits = |x: &[f32]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let direct: Vec<f64> = (0..8 * count).map(direct).collect();
    let mut first: Option<(Vec<u32>, Vec<u32>)> = None;
    for (mut shaper, mut matched) in [(Shaper::new(), Matched::new()), (Shaper::portable(), Matched::portable())] {
        for &piece in pieces {
            let (mut samples, mut symbols) = (vec![0.0; 32 * count], vec![0.0; 8 * count]);
            (shaper, matched) = if piece == count { (shaper, matched) } else { (shaper.clone(), matched.clone()) };
            shaper.shape(&[0; DELAY / 4], &mut [0.0; 8 * SAMPLES * DELAY / 4]);
            matched.receive(&[0.0; 8 * DELAY], &mut [0.0; 2 * DELAY]);
            for (b, s) in bytes.chunks(piece).zip(samples.chunks_mut(32 * piece)) {
                shaper.shape(b, s);
            }
            for (s, o) in samples.chunks(32 * piece).zip(symbols.chunks_mut(8 * piece)) {
                matched.receive(s, o);
            }
            assert!(samples.iter().zip(&want).all(|(a, b)| (f64::from(*a) - b).abs() < 1e-6), "piece {piece}");
            assert!(symbols.iter().zip(&direct).all(|(a, b)| (f64::from(*a) - b).abs() < 1e-6), "piece {piece}");
            let now = (bits(&samples), bits(&symbols));
            assert!(*first.get_or_insert_with(|| now.clone()) == now, "piece {piece}");
        }
    }
}

#[test]
fn filters_accept_nothing_silence_and_broken_samples() {
    let mut matched = Matched::new();
    Shaper::new().shape(&[], &mut []);
    matched.receive(&[], &mut []);
    let mut one = [7.0; 2];
    matched.receive(&[0.0; 8], &mut one);
    assert!(one[0] == 0.0 && one[1] == 0.0);
    matched.receive(&[f32::NAN, f32::INFINITY, f32::MAX, f32::MIN, 0.0, -0.0, 1e-45, 1.0], &mut one);
    let mut out = [0.0; 2 * DELAY + 2];
    matched.receive(&[0.0; 8 * DELAY + 8], &mut out);
    assert!(out[0].is_nan() && out[2 * DELAY] == 0.0 && out[2 * DELAY + 1] == 0.0, "old samples must leave the filter");
}

struct Temp(PathBuf);

impl Temp {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("haar-modem-test-{tag}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const FILE: Item = Item { set: "s", name: "f.bin", url: "https://example.invalid/", bytes: 3, sha256: ABC };

#[test]
#[cfg_attr(miri, ignore = "needs the file system")]
fn fetch_catches_truncated_corrupted_and_interrupted_files() {
    let t = Temp::new("faults");
    let (done, part) = (t.0.join("f.bin"), t.0.join("f.bin.part"));
    let write = |job: &Job<'_>, data: &[u8]| fs::write(job.part, data).map_err(|e| Failure::Other(e.to_string()));

    let r = fetch_one(&FILE, &t.0, &mut |j| write(j, b"ab"));
    assert!(matches!(r, Err(Error::WrongSize { want: 3, got: 2 })) && !done.exists() && !part.exists());
    let r = fetch_one(&FILE, &t.0, &mut |j| write(j, b"abd"));
    assert!(matches!(r, Err(Error::WrongHash { .. })) && !done.exists() && !part.exists());

    let r = fetch_one(&FILE, &t.0, &mut |j| {
        write(j, b"a")?;
        Err(Failure::Other("cut".into()))
    });
    assert!(matches!(r, Err(Error::Transfer(_))) && !done.exists() && part.exists());
    let mut calls = 0;
    let r = fetch_one(&FILE, &t.0, &mut |j| {
        assert!(j.resume);
        calls += 1;
        if calls == 1 {
            write(j, b"ab")?;
            return Err(Failure::Cut("line dropped".into()));
        }
        write(j, b"abc")
    });
    assert_eq!((r.unwrap(), calls), (Outcome::Verified, 2));
    assert!(done.exists() && !part.exists());
    let mut never = |_: &Job<'_>| -> Result<(), Failure> { panic!("must not download again") };
    assert_eq!(fetch_one(&FILE, &t.0, &mut never).unwrap(), Outcome::Present);

    fs::write(&done, b"abX").unwrap();
    fs::write(&part, b"abc").unwrap();
    assert_eq!(fetch_one(&FILE, &t.0, &mut never).unwrap(), Outcome::Verified);

    for stale in [&b"X"[..], b"abX", b"too long"] {
        fs::remove_file(&done).unwrap();
        fs::write(&part, stale).unwrap();
        let mut fresh = 0;
        let r = fetch_one(&FILE, &t.0, &mut |j| {
            if j.resume {
                return if stale.len() == 1 { write(j, b"Xbc") } else { Err(Failure::RangeRefused) };
            }
            fresh += 1;
            write(j, b"abc")
        });
        assert_eq!(r.unwrap(), Outcome::Verified);
        assert_eq!(fresh, 1);
    }
}

#[test]
#[cfg_attr(miri, ignore = "starts a process")]
fn curl_refuses_plain_http_and_reports_a_dead_server() {
    let t = Temp::new("curl");
    let part = t.0.join("x.part");
    for (url, code) in [("http://127.0.0.1:9/x", "code 1"), ("file:///C:/Windows/win.ini", "code 1"), ("https://127.0.0.1:9/x", "code 7")] {
        let job = Job { url, part: &part, limit: 10, resume: false };
        let Err(Failure::Other(why)) = run_curl(curl_command(&job)) else { panic!("{url} was accepted") };
        assert!(why.ends_with(code), "{url}: {why}");
        assert!(!part.exists());
    }
}

#[test]
fn manifest_rejects_dangerous_rows() {
    assert!(validate(&[FILE]).is_ok());
    for name in ["", ".", "..", "../x", "a/b", "a\\b", "c:x", "con.png", "com1.png", "x.", ".x", "x.part", "A.png", "x y"] {
        assert!(validate(&[Item { name, ..FILE }]).is_err(), "{name}");
    }
    assert!(validate(&[Item { url: "http://example.invalid/", ..FILE }]).is_err());
    assert!(validate(&[Item { sha256: "abc", ..FILE }]).is_err());
    assert!(validate(&[FILE, FILE]).is_err());
}

fn sent(image: &Image, step: u8) -> (Sender, Vec<(Layer, Vec<u8>)>) {
    let mut sender = Sender::new(image).unwrap();
    sender.spare = step % 2 == 1;
    let tiles: Vec<usize> = (0..sender.picture().tiles()).collect();
    let pack = |layer| {
        let mut bytes = Vec::new();
        sender.pack(&Packet { layer, step, tiles: &tiles }, &mut bytes).unwrap();
        (layer, bytes)
    };
    let packets = Layer::ALL.map(pack).to_vec();
    (sender, packets)
}

#[test]
fn codec_layers_arrive_in_any_order_and_match_the_sender() {
    let sizes = [(1, 1), (33, 31), (1, 70), (70, 1), (32, 32), (95, 64)];
    let (sizes, skip) = if cfg!(miri) { (&sizes[..1], 7) } else { (&sizes[..], 1) };
    for &(width, height) in sizes {
        for (_, pattern) in PATTERNS.into_iter().step_by(skip) {
            let image = synthetic(pattern, width, height).unwrap();
            for step in [0, STEPS - 1] {
                let (sender, packets) = sent(&image, step);
                let tiles: Vec<usize> = (0..sender.picture().tiles()).collect();
                let mut receiver = Picture::blank(width, height).unwrap();
                for (layer, bytes) in packets.iter().rev() {
                    let mut alone = Picture::blank(width, height).unwrap();
                    alone.unpack(&Packet { layer: *layer, step, tiles: &tiles }, bytes).unwrap();
                    assert!(alone.has(*layer, 0) && alone.image().is_some());
                    receiver.unpack(&Packet { layer: *layer, step, tiles: &tiles }, bytes).unwrap();
                }
                assert_eq!(receiver.image(), sender.picture().image());
                if step == 0 {
                    assert!(image.psnr(&receiver.image().unwrap()).unwrap() > 40.0);
                }
            }
        }
    }
}

#[test]
fn codec_keeps_flat_pictures_flat_and_tiny() {
    for value in [0, 128, 255] {
        let image = Image::new(32, 32, vec![value; 1024]).unwrap();
        let (sender, packets) = sent(&image, 0);
        let got = sender.picture().image().unwrap();
        assert!(got.pixels().iter().all(|p| p.abs_diff(value) <= 1));
        assert!(packets.iter().map(|p| p.1.len()).sum::<usize>() <= 8, "{packets:?}");
    }
}

#[test]
fn codec_refuses_bad_packets_and_keeps_what_it_had() {
    let image = synthetic(Pattern::White, 64, 32).unwrap();
    let (sender, packets) = sent(&image, 5);
    let mut receiver = Picture::blank(64, 32).unwrap();
    for (layer, bytes) in &packets {
        receiver.unpack(&Packet { layer: *layer, step: 5, tiles: &[0, 1] }, bytes).unwrap();
    }
    for (layer, bytes) in &packets {
        let layer = *layer;
        let longer = [&[7], &bytes[..]].concat();
        for bad in [&bytes[1..], &longer, &[], &[0], &[0; 600], &[255; 600]] {
            assert!(receiver.unpack(&Packet { layer, step: 5, tiles: &[0, 1] }, bad).is_none());
        }
        assert!(receiver.unpack(&Packet { layer, step: 5, tiles: &[0] }, bytes).is_none());
        assert!(receiver.unpack(&Packet { layer, step: 5, tiles: &[0, 2] }, bytes).is_none());
        assert!(receiver.unpack(&Packet { layer, step: STEPS, tiles: &[0, 1] }, bytes).is_none());
    }
    assert_eq!(receiver.image(), sender.picture().image());
    assert!(Picture::blank(0, 5).is_none() && Picture::blank(usize::MAX, 2).is_none());
}

#[test]
fn a_lost_preview_is_drawn_from_its_spare() {
    let image = synthetic(Pattern::Ramp, 128, 64).unwrap();
    let mut quality = [0.0; 2];
    for (spare, quality) in [false, true].into_iter().zip(&mut quality) {
        let (mut sender, mut receiver) = (Sender::new(&image).unwrap(), Picture::blank(128, 64).unwrap());
        sender.spare = spare;
        for tile in (0..8).filter(|&tile| tile != 3) {
            let (packet, mut bytes) = (Packet { layer: Layer::Base, step: 5, tiles: &[tile] }, Vec::new());
            sender.pack(&packet, &mut bytes).unwrap();
            receiver.unpack(&packet, &bytes).unwrap();
        }
        *quality = image.psnr(&receiver.image().unwrap()).unwrap();
        receiver.forget(Layer::Base, 7);
        assert!(receiver.image().is_some());
    }
    assert!(quality[1] > quality[0], "{quality:?}");
}

#[test]
fn codec_handles_packets_with_no_tiles() {
    let image = synthetic(Pattern::Ramp, 32, 32).unwrap();
    let (mut sender, mut bytes) = (Sender::new(&image).unwrap(), Vec::new());
    for layer in Layer::ALL {
        bytes.clear();
        let nothing = Packet { layer, step: 0, tiles: &[] };
        sender.pack(&nothing, &mut bytes).unwrap();
        assert_eq!(bytes, [if layer == Layer::Base { 2 } else { 1 }]);
        Picture::blank(32, 32).unwrap().unpack(&nothing, &bytes).unwrap();
    }
}

#[test]
fn entropy_tables_stay_full_for_extreme_counts() {
    let mut counts = [[0; SYMBOLS]; TABLES];
    counts[1] = [1 << 40; SYMBOLS];
    counts[2][15] = 1 << 50;
    counts[3][0] = 1;
    for row in Tables::sizes(&counts) {
        assert!(row.iter().sum::<u16>() == 4096 && row.iter().all(|&n| n > 0));
    }
    let _ = Tables::new(&Tables::sizes(&counts));
}

#[test]
#[cfg_attr(miri, ignore = "slow; the other codec tests cover the same portable code")]
fn codec_output_never_changes_on_either_path() {
    for start in [Sender::new, Sender::portable] {
        let mut all = String::new();
        for (_, pattern) in PATTERNS {
            let image = synthetic(pattern, 70, 45).unwrap();
            let mut hash = Sha256::default();
            for step in 0..STEPS {
                let mut sender = start(&image).unwrap();
                sender.spare = step % 2 == 1;
                let count = sender.picture().tiles();
                for (layer, each) in Layer::ALL.into_iter().zip([4, 4, 2]) {
                    let apart = count.div_ceil(each);
                    for first in 0..apart {
                        let tiles: Vec<usize> = (first..count).step_by(apart).collect();
                        let mut bytes = Vec::new();
                        sender.pack(&Packet { layer, step, tiles: &tiles }, &mut bytes).unwrap();
                        hash.update(&u32::try_from(bytes.len()).unwrap().to_le_bytes());
                        hash.update(&bytes);
                    }
                    hash.update(sender.picture().image().unwrap().pixels());
                }
            }
            all += &hash.finish();
        }
        assert_eq!(hex(all.as_bytes()), "6867cc653c0e873cafb6c222adac2619a9149bf830d861e7785b7a5fbb95c43f");
    }
}

#[test]
fn crc_scrambler_and_soft_values_match_their_definitions() {
    let slow = |data: &[u8]| {
        let mut state = 0xFFFFu32;
        for bit in data.iter().flat_map(|b| (0..8).map(move |i| u32::from(b >> i & 1))) {
            state = state << 1 ^ if (state >> 15 ^ bit) & 1 == 1 { 0x1_A097 } else { 0 };
        }
        u16::try_from(state & 0xFFFF).unwrap().reverse_bits()
    };
    for data in [&b""[..], b"\0", b"\0\0", b"123456789"] {
        assert_eq!(crc16(data), slow(data));
        let mut whole = data.to_vec();
        whole.extend(crc16(data).to_le_bytes());
        assert_eq!(crc16(&whole), 0);
        for bit in 0..8 * whole.len() {
            whole[bit / 8] ^= 1 << (bit % 8);
            assert_ne!(crc16(&whole), 0);
            whole[bit / 8] ^= 1 << (bit % 8);
        }
    }
    let published = b"0001110001110001101110010001101110101001";
    assert!((0..).zip(published).all(|(i, want)| scramble(0) >> i & 1 == u64::from(want - b'0')));
    assert!((0..200).all(|at| scramble(at) >> 1 == scramble(at + 1) & u64::MAX >> 1));
    let tie = LEVEL / 12.0;
    let mut soft = [0; 11];
    soften(&[0.0, LEVEL, -LEVEL, 9.0, -9.0, f32::INFINITY, f32::NEG_INFINITY, tie, -tie, f32::NAN, -f32::NAN], Rate::Half, &mut soft);
    assert_eq!(soft, [0, 6, -6, 24, -24, 24, -24, 1, 0, -24, -24]);
}

fn decode(decoder: &mut Decoder, jobs: &[(Vec<i8>, Rate, usize)]) -> Vec<(Vec<u8>, bool)> {
    for (soft, rate, bytes) in jobs {
        decoder.load(soft, *rate, *bytes);
    }
    decoder.run();
    (0..jobs.len()).map(|place| decoder.read(place)).map(|(bytes, good)| (bytes.to_vec(), good)).collect()
}

#[test]
fn every_rate_and_length_survives_and_fixes_errors() {
    let (mut fast, mut safe) = (Decoder::default(), Decoder::portable());
    for rate in Rate::ALL {
        let lengths = if cfg!(miri) { vec![2, 3] } else { (2..40).chain([rate.longest() - 1, rate.longest()]).collect() };
        for bytes in lengths {
            let mut data: Vec<u8> = (2..bytes).map(|i| u8::try_from(i * 37 % 256).unwrap()).collect();
            data.extend(crc16(&data).to_le_bytes());
            let mut sent = Stream::default();
            sent.push(1, 3);
            encode(&data, rate, &mut sent);
            assert_eq!(sent.len(), 3 + rate.coded_bits(bytes));
            let mut soft: Vec<i8> = (3..sent.len()).map(|i| if sent.bytes()[i / 8] >> (i % 8) & 1 == 1 { -100 } else { 100 }).collect();
            let at = soft.len() / 2;
            soft[at] = -soft[at];
            assert_eq!(decode(&mut fast, &[(soft.clone(), rate, bytes)]), [(data.clone(), true)], "{rate:?} {bytes}");
            assert_eq!(decode(&mut safe, &[(soft, rate, bytes)]), [(data, true)], "{rate:?} {bytes}");
        }
    }
}

#[test]
fn mixed_batches_survive_garbage_and_both_decoders_agree() {
    let (mut fast, mut safe, mut r) = (Decoder::default(), Decoder::portable(), Rng::new(9, 9));
    let mut hash = Sha256::default();
    for round in 0..if cfg!(miri) { 2 } else { 200 } {
        let (mut jobs, mut want) = (Vec::new(), Vec::new());
        for lane in 0..=round % LANES {
            let (rate, bytes) = (Rate::ALL[r.below(5)], 2 + r.below(if cfg!(miri) { 4 } else { 60 }));
            let mut data: Vec<u8> = (2..bytes).map(|_| u8::try_from(r.below(256)).unwrap()).collect();
            data.extend(crc16(&data).to_le_bytes());
            let mut sent = Stream::default();
            encode(&data, rate, &mut sent);
            let mut value = |i: usize| match (round + lane) % 5 {
                0 => i8::try_from(r.below(49)).unwrap() - 24,
                1 => 24 - 48 * i8::try_from(r.below(2)).unwrap(),
                2 => i8::MIN,
                _ => (if sent.bytes()[i / 8] >> (i % 8) & 1 == 1 { -4 } else { 4 }) + i8::try_from(r.below(7)).unwrap() - 3,
            };
            jobs.push(((0..rate.coded_bits(bytes)).map(&mut value).collect(), rate, bytes));
            want.push(((round + lane) % 5 > 2).then_some((data, true)));
        }
        let got = decode(&mut fast, &jobs);
        assert_eq!(got, decode(&mut safe, &jobs));
        assert!(got.iter().zip(&want).all(|(got, want)| want.as_ref().is_none_or(|want| want == got)));
        for (out, _) in &got {
            hash.update(out);
        }
    }
    if !cfg!(miri) {
        assert_eq!(hash.finish(), "94a9027737a685fc3f4388bc415c48d5d0e3434bfa8ea9f800bd7816f9c3205b");
    }
}

#[test]
fn headers_round_trip_and_reject_unknown_values() {
    let top = Header { layer: Layer::Fine, rate: Rate::FiveSixths, each: 1, group: 1023, bytes: 511, step: 15, image: 15 };
    for (power, layer) in (0..=10).zip(Layer::ALL.into_iter().cycle()) {
        for group in [0, (1023 >> power) / 2, 1023 >> power] {
            let header = Header { layer, each: 1 << power, group, ..top };
            assert_eq!(Header::unpack(header.pack()), Some(header));
        }
    }
    assert_eq!(top.pack(), [0xfe, 0xff, 0xff, 0xff]);
    assert_eq!(Header::unpack([0xff; 4]), None, "there is no sixteenth layer and rate");
    assert_eq!(Header::unpack([0, 0x80, 0xff, 0xff]), None, "an empty slot names no size");
}

#[test]
fn groups_cover_every_tile_once_and_never_touch() {
    let shapes = if cfg!(miri) { vec![(8, 8), (5, 7)] } else { (1..=32).flat_map(|w| [1, 2, 3, 8, 16, 21, 32].map(|h| (w, h))).collect() };
    for (wide, high) in shapes {
        let picture = Picture::portable(32 * wide, 32 * high).unwrap();
        for each in [1, 2, 4, 8, 16, 32, 1024] {
            let apart = (wide * high).div_ceil(each.into());
            let (mut owner, mut tiles) = (vec![u16::MAX; wide * high], Vec::new());
            for group in 0..=u16::try_from(apart).unwrap() {
                let header = Header { layer: Layer::Base, rate: Rate::Half, each, group, bytes: 0, step: 0, image: 0 };
                let real = header.tiles(&picture, &mut tiles).is_some();
                assert_eq!(real, usize::from(group) < apart);
                for &tile in tiles.iter().filter(|_| real) {
                    assert_eq!(std::mem::replace(&mut owner[tile], group), u16::MAX, "a tile belongs to two groups");
                }
            }
            if each <= 4 && wide * high >= 32 {
                assert!((0..owner.len()).all(|t| owner[t] != owner[picture.partner(t)]), "{wide}x{high} by {each}: a spare travels with its own tile");
            }
            assert!(!owner.contains(&u16::MAX));
            if each <= 16 && wide * high >= 32 && wide.min(high) > 1 {
                let beside = |t: usize| !(t + 1).is_multiple_of(wide) && owner[t] == owner[t + 1];
                let below = |t: usize| t + wide < owner.len() && owner[t] == owner[t + wide];
                assert!(!(0..owner.len()).any(|t| beside(t) || below(t)), "{wide}x{high} by {each}");
            }
        }
    }
}

#[test]
fn receiver_names_every_way_a_packet_can_fail() {
    let fine = [Rate::FiveSixths, Rate::Half, Rate::TwoThirds, Rate::FiveSixths].map(Code::once);
    let plan = Plan { tiles: [4, 1, 2], codes: [[Code::once(Rate::Half); 4], [Code::once(Rate::TwoThirds); 4], fine], steps: [9; 3], spare: true };
    let (width, height) = if cfg!(miri) { (32, 9) } else { (40, 33) };
    let image = synthetic(PATTERNS[7].1, width, height).unwrap();
    let sent = send(&image, 33, &plan).unwrap();
    let mut line = vec![0.0; 8 * sent.stream.bytes().len()];
    modulate(sent.stream.bytes(), &mut line);
    let (at, header) = sent.frames[0];
    let end = 2 * header.symbols();
    let mut receiver = Receiver::new(width, height, 1).unwrap();
    let blank = receiver.picture().image();
    assert_eq!(receiver.receive(&[]), Err(Lost::Short));
    assert_eq!(receiver.receive(&line[2 * at..][..PAYLOAD_AT]), Err(Lost::Short));
    assert_eq!(receiver.receive(&vec![f32::NAN; end]), Err(Lost::Header));
    assert_eq!(Receiver::new(width, height, 2).unwrap().receive(&line), Err(Lost::Stranger));
    let mut hurt = line[..end].to_vec();
    hurt[PAYLOAD_AT..].iter_mut().step_by(2).for_each(|v| *v = -*v);
    assert_eq!(receiver.receive(&hurt), Err(Lost::Payload(header)));
    assert_eq!(receiver.picture().image(), blank, "a lost packet must not touch the picture");
    hurt.copy_from_slice(&line[..end]);
    hurt[HEADER_AT..][..(PAYLOAD_AT - HEADER_AT) / 3].fill(0.0);
    assert_eq!(receiver.receive(&hurt), Ok(header), "two thirds of a header are enough");
    for &(at, header) in &sent.frames {
        assert_eq!(receiver.receive(&line[2 * at..]), Ok(header));
    }
    assert!(image.psnr(&receiver.picture().image().unwrap()).unwrap() > 25.0);
}

#[test]
fn copies_add_up_and_one_good_copy_is_always_enough() {
    let (width, height) = if cfg!(miri) { (32, 9) } else { (64, 32) };
    let image = synthetic(PATTERNS[7].1, width, height).unwrap();
    let plan = Plan { tiles: [2, 0, 0], codes: [[Code { rate: Rate::TwoThirds, copies: 3 }; 4]; 3], steps: [3; 3], spare: true };
    let sent = send(&image, 0, &plan).unwrap();
    let (starts, header) = (sent.starts(), sent.frames[0].1);
    assert!(starts.len() == 3 && sent.frames.iter().all(|(_, h)| *h == header));
    let mut clean = vec![0.0; 8 * sent.stream.bytes().len()];
    modulate(sent.stream.bytes(), &mut clean);
    let whole = |at: usize| 2 * starts[at]..2 * (starts[at] + header.symbols());
    let mut want = Receiver::new(width, height, 0).unwrap();
    assert_eq!(want.receive(&clean), Ok(header));
    for alive in 0..if cfg!(miri) { 2 } else { 8 } {
        let (mut silent, mut lies) = (clean.clone(), clean.clone());
        for copy in (0..3).filter(|copy| alive >> copy & 1 == 0) {
            silent[whole(copy)].fill(0.0);
            lies[whole(copy)][PAYLOAD_AT..].iter_mut().for_each(|v| *v *= -5.0);
            lies[whole(copy)][PAYLOAD_AT..][..4].copy_from_slice(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX]);
        }
        for (line, hurt) in [(silent, Lost::Header), (lies, Lost::Payload(header))] {
            let mut receiver = Receiver::new(width, height, 0).unwrap();
            let results = receiver.receive_all(&line, &starts);
            if alive == 0 {
                assert_eq!(results, [Err(hurt); 3]);
            } else {
                let fine = |copy: usize| alive >> copy & 1 == 1 || hurt != Lost::Header;
                assert!((0..3).all(|copy| results[copy] == if fine(copy) { Ok(header) } else { Err(hurt) }), "{alive}: {results:?}");
                assert_eq!(receiver.picture().image(), want.picture().image());
            }
        }
    }
    let other = send(&image, 0, &Plan { steps: [9; 3], ..plan }).unwrap();
    let mut both = clean.clone();
    both.extend(other.stream.bytes().iter().flat_map(|b| (0..8).map(move |i| if b >> i & 1 == 1 { -LEVEL } else { LEVEL })));
    let starts = [starts[0], clean.len() / 2, starts[1]];
    let got = Receiver::new(width, height, 0).unwrap().receive_all(&both, &starts);
    assert_eq!(got, [Ok(header), Ok(other.frames[0].1), Ok(header)], "different headers are never added up");
}

#[test]
#[expect(clippy::suboptimal_flops, reason = "plain formulas read better")]
fn listener_finds_packets_at_any_time_and_phase_and_ignores_the_rest() {
    let image = synthetic(PATTERNS[7].1, 32, 9).unwrap();
    let plan = Plan { tiles: [1, 1, 0], codes: [[Code::once(Rate::TwoThirds); 4]; 3], steps: [9; 3], spare: true };
    let sent = send(&image, 0, &plan).unwrap();
    let (all, first) = (sent.stream.len() / 2, sent.frames[0].1.symbols());
    let want: Vec<_> = sent.frames.iter().map(|&(at, h)| (at, Ok(h))).collect();
    let hear = |recording: &[f32]| listen(&mut Receiver::new(32, 9, 0).unwrap(), recording);
    let (steps, room) = (if cfg!(miri) { 1 } else { 40 }, 2 * (4 * all + 200));
    for i in 0..steps {
        let i = f64::from(i);
        let burst = Burst { at: 40.0 + i / 8.0 + i / 999.0, phase: i * 0.13, strength: 10f64.powf(i / 8.0 - 2.0) };
        let mut recording = vec![0.0; room];
        add_burst(&mut recording, (&sent.stream, 0, all), burst);
        let got = hear(&recording);
        assert_eq!(got.iter().map(|g| g.1).collect::<Vec<_>>(), want.iter().map(|w| w.1).collect::<Vec<_>>(), "{burst:?}");
        for ((at, _), (start, _)) in got.iter().zip(&want) {
            assert!((at - burst.at - f64::from(u32::try_from(4 * start).unwrap())).abs() < 0.01, "{burst:?}: {at}");
        }
    }
    if cfg!(miri) {
        return;
    }
    let usual = Burst { at: 300.0, phase: 0.1, strength: 1.0 };
    let mut recording = vec![0.0; room + 2_000];
    add_burst(&mut recording, (&sent.stream, 0, all), usual);
    for cut in [2 * 4 * 62, 2 * (300 + 4 * 30), 2 * (300 + 4 * first) - 200] {
        let late = hear(&recording[cut..]);
        assert_eq!(late.len(), if cut < 600 { 2 } else { 1 }, "the start is missing from {cut}");
        assert_eq!(late.last().unwrap().1, want[1].1);
    }
    assert_eq!(hear(&recording[..2 * (300 + 4 * first + 200)]).len(), 1, "the second packet is cut off");
    add_burst(&mut recording, (&sent.stream, 0, 63), Burst { at: 48.0, ..usual });
    assert_eq!(hear(&recording).len(), 2, "a lone preamble right before a packet hides nothing");
    add_burst(&mut recording, (&sent.stream, 0, first), Burst { at: 642.0, phase: 0.4, strength: 5.0 });
    assert!(hear(&recording).contains(&(hear(&recording)[0].0, want[0].1)), "the louder of two colliding packets survives");
    for (value, size) in [(0.0, 0), (1.0, 1), (0.5, 126), (0.0, 9_000), (f32::NAN, 9_000), (f32::INFINITY, 9_001), (f32::MAX, 9_000), (1.0, 9_000)] {
        assert_eq!(hear(&vec![value; size]), []);
    }
    for broken in [f32::NAN, f32::NEG_INFINITY, f32::MAX] {
        let mut hurt = vec![0.0; room + 2_000];
        add_burst(&mut hurt, (&sent.stream, 0, all), usual);
        hurt[..400].fill(broken);
        assert_eq!(hear(&hurt).len(), 2, "{broken} just before a packet is forgotten in time");
    }
    let flat = Image::new(64, 64, vec![9; 4096]).unwrap();
    let sent = send(&flat, 14, &Plan { tiles: [4, 4, 0], steps: [5; 3], ..plan }).unwrap();
    let mut recording = vec![0.0; 4 * sent.stream.len() + 2_000];
    add_burst(&mut recording, (&sent.stream, 0, sent.stream.len() / 2), usual);
    let heard = listen(&mut Receiver::new(64, 64, 14).unwrap(), &recording);
    assert_eq!(heard.len(), sent.frames.len(), "nothing inside a packet looks like another one");
    assert!(fits(&[0.0; 200], 5).iter().all(|&fit| fit == 0.0));
    let (mut r, mut noise) = (Rng::new(4, 4), vec![0.0; 2 * (70 + 63)]);
    noise.fill_with(|| normal(u32::try_from(r.next() >> 32).unwrap()));
    for (at, fit) in fits(&noise, 70).into_iter().enumerate() {
        let (mut sum, mut energy) = ([0.0; 2], 0.0);
        for (pair, bit) in noise[2 * at..].as_chunks::<2>().0.iter().zip(PREAMBLE) {
            let sign = if *bit == b'1' { -1.0 } else { 1.0 };
            sum = [sum[0] + sign * pair[0], sum[1] + sign * pair[1]];
            energy += pair[0] * pair[0] + pair[1] * pair[1];
        }
        let want = (sum[0] * sum[0] + sum[1] * sum[1]) / (63.0 * energy);
        assert!((fit - want).abs() < 1e-5, "position {at} of a rail with nothing to spare");
    }
}

#[test]
fn loud_pictures_get_smaller_packets_then_coarser_steps_and_huge_ones_are_refused() {
    let (side, step) = if cfg!(miri) { (32, 6) } else { (64, 0) };
    let plan = Plan { tiles: [4, 4, 32], codes: [[Code::once(Rate::Half); 4]; 3], steps: [step; 3], spare: true };
    let mut r = Rng::new(8, 8);
    let noisy = Image::new(side, side, (0..side * side).map(|_| if r.below(2) == 0 { 0 } else { 255 }).collect()).unwrap();
    let sent = send(&noisy, 0, &plan).unwrap();
    assert!(sent.frames.iter().all(|(_, h)| h.bytes <= 511 && (h.step == step || h.each == 1)));
    assert!(sent.frames.iter().any(|(_, h)| h.step > step) && sent.frames.iter().any(|(_, h)| h.each > 1));
    if !cfg!(miri) {
        assert!(send(&Image::new(1, 1 << 16, vec![9; 1 << 16]).unwrap(), 0, &plan).is_none());
        assert!(send(&Image::new(1, 1 << 15, vec![9; 1 << 15]).unwrap(), 0, &plan).is_some(), "1,024 tiles fit");
    }
    for bad in [3, 6, 2048] {
        assert!(send(&noisy, 0, &Plan { tiles: [4, bad, 2], ..plan }).is_none());
    }
}

#[test]
#[cfg_attr(miri, ignore = "Miri nudges exp, and there's no unsafe code here")]
fn loss_formula_stays_a_probability_and_moves_the_right_way() {
    for fades in [vec![2.0], vec![f64::INFINITY], vec![f64::NEG_INFINITY], fades(5.0)] {
        for copies in 1..=3 {
            let all = strengths(&fades, copies);
            assert!((all.iter().map(|s| s.1).sum::<f64>() - 1.0).abs() < 1e-6 && all.iter().all(|s| !s.0.is_nan() && s.1 >= 0.0));
        }
    }
    for rate in Rate::ALL {
        assert_eq!((loss(rate, 100, f64::INFINITY), loss(rate, 100, f64::NEG_INFINITY)), (0.0, 1.0));
        for bytes in [6, 50, 512] {
            let curve: Vec<f64> = (-100..=300).map(|db| loss(rate, bytes, f64::from(db) / 10.0)).collect();
            assert!(curve.iter().all(|p| (0.0..=1.0).contains(p)), "{rate:?} {bytes}");
            assert!(curve.windows(2).all(|w| w[1] <= w[0]), "more signal must not lose more: {rate:?} {bytes}");
        }
    }
}

#[test]
#[cfg_attr(miri, ignore = "thousands of plans, and there's no unsafe code here")]
#[expect(clippy::cast_precision_loss, reason = "a few thousand symbols")]
fn chosen_plans_fit_their_budget_and_keep_their_promise() {
    let (width, height) = (100, 70);
    let image = synthetic(PATTERNS[7].1, width, height).unwrap();
    let study = Study::new(&image).unwrap();
    let airs = [Air::Known(3.0), Air::Known(f64::INFINITY), Air::Fading(9.0), Air::Unsure(&[0.0, 9.0])];
    for air in airs {
        for budget in [0.0, 0.1, 0.5, 4.0] {
            for protection in [Protection::Flat, Protection::Equal, Protection::Mixed, Protection::Unequal] {
                let (plan, sent) = study.send(&image, (air, budget), protection).unwrap();
                assert!(sent.stream.len() as f64 / 2.0 <= budget * (width * height) as f64);
                let used = || (0..3).filter(|&i| plan.tiles[i] > 0);
                assert!(used().next().is_none_or(|first| first == 0), "details without a base are useless");
                if protection != Protection::Unequal {
                    assert!(used().all(|i| plan.codes[i] == plan.codes[0]));
                }
                if protection != Protection::Mixed {
                    assert!(plan.codes.iter().all(|r| *r == [r[0]; 4]));
                }
                if protection == Protection::Flat {
                    assert!(used().all(|i| plan.tiles[i] == plan.tiles[0]));
                }
            }
        }
    }
    let (_, hopeless) = study.send(&image, (Air::Known(-20.0), 1.0), Protection::Unequal).unwrap();
    assert!(hopeless.frames.is_empty(), "nothing gets through, so nothing is sent");
}
