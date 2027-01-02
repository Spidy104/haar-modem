#![expect(clippy::suboptimal_flops, reason = "checks and baselines read better as plain formulas")]

use haar_modem::choose::{self, Air, Protection, Study};
use haar_modem::codec::{Layer, Packet, Picture, STEPS, SYMBOLS, Sender, TABLES, TABLE_SETS, TILE, TRAINED, Tables};
use haar_modem::coding::{Decoder, LANES, Rate, Stream, crc16, encode, soften};
use haar_modem::fetch::{self, Batch, Error, Failure, Item, Job, Outcome};
use haar_modem::flate::{adler32, crc32, crc32_portable, inflate};
use haar_modem::image::{Image, PATTERNS, synthetic};
use haar_modem::modem::{
    BLOCK_BITS, JOB_BITS, LEVEL, Link, add_noise, count_errors, demodulate, modulate, noise_level, tail_probability,
};
use haar_modem::packet::{self, Code, HEADER_AT, Header, Lost, PAYLOAD_AT, PREAMBLE, Plan, Receiver, Sent};
use haar_modem::rng::{Noise, Rng, normal};
use haar_modem::sha256::{Sha256, hex};
use haar_modem::sync::{Burst, add_burst, fits, listen};
use haar_modem::wave::{DELAY, Matched, SAMPLES, Shaper};
use haar_modem::zip::{Member, members};
use std::ops::Range;
use std::fs::{self, File};
use std::hint::black_box;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const WORKERS: usize = 4;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data");

const SETS: [(&str, &str, &str); 5] = [
    ("synthetic", "always available, made here", "ours"),
    ("sipi", "quick check", "research use; many copyrights unknown (sipi.usc.edu/database)"),
    ("rawzor", "tuning only", "redistribution allowed, no selling, mark changes (imagecompression.info)"),
    ("kodak", "final test only", "site author's understanding: unrestricted usage (r0k.us/graphics/kodak)"),
    ("clic", "final test only", "not verified by its makers, so for local tests only (archive.compression.cc/datasets)"),
];

macro_rules! kodak {
    ($n:literal, $bytes:literal, $sha:expr) => {
        Item {
            set: "kodak",
            name: concat!("kodim", $n, ".png"),
            url: concat!("https://r0k.us/graphics/kodak/kodak/kodim", $n, ".png"),
            bytes: $bytes,
            sha256: $sha,
        }
    };
}

macro_rules! sipi {
    ($n:literal, $bytes:literal, $sha:expr) => {
        Item {
            set: "sipi",
            name: concat!($n, ".tiff"),
            url: concat!("https://sipi.usc.edu/database/download.php?vol=misc&img=", $n),
            bytes: $bytes,
            sha256: $sha,
        }
    };
}

const MANIFEST: [Item; 32] = [
    sipi!("5.1.09", 65_670, "64210a233aeaf4c8d76232daa2b8e9dabd251c89e00771b5b316b60e4844d2e4"),
    sipi!("5.1.10", 65_670, "046ade1c2ee9a92117a0373b54db79d27e2fdc724649c7c15ae3fdb95fca0522"),
    sipi!("5.1.11", 65_670, "475b9329d3def5f97c2e73c82d2d532accbcdd50de2999e72e47cfcdeb6a7c13"),
    sipi!("5.1.12", 65_670, "ec07e39dd5a342e91d56852a971d45bd3ec31ccca778ade7ebcfe47a2fc215ac"),
    sipi!("5.1.13", 65_670, "92ef9dd86f3c0edbbcdad50d63229d6633df560308b60b96cb045e570be02e18"),
    sipi!("5.1.14", 65_670, "d42dc6b19d2f041a0ada000ac8d028e9caa9a3a4a1f4396110191ecf137a7050"),
    Item {
        set: "rawzor",
        name: "gray8bit.zip",
        url: "https://imagecompression.info/test_images/gray8bit.zip",
        bytes: 108_535_767,
        sha256: "711b32ea52af41a1f07c8d6d877fbc1a13c155e49e0394e2c148b147c3d5e102",
    },
    Item {
        set: "clic",
        name: "professional-valid-2020.zip",
        url: "https://data.vision.ee.ethz.ch/cvl/clic/professional_valid_2020.zip",
        bytes: 134_834_429,
        sha256: "00be38092ade2ab5163b65f7f6523d46c7bca147007f559adbb02c0afc236b7d",
    },
    kodak!("01", 736_501, "a56e27cbf5f843c048b6af1d6e090760e9c92fadba88b7dee0205918a37523bd"),
    kodak!("02", 617_995, "4f4b74a79237e311d72cad958237b5f7088d8bce1c82305ebefe1a70e3022dfd"),
    kodak!("03", 502_888, "e25ca1ff2f0c0cb5fdfd5f9b0a0bb21ac4c3de3c84a67f35b09a85d3306249db"),
    kodak!("04", 637_432, "e3b946107c5d3441c022f678d0c3caf1e224d81b1604ba840a4f88e562de61aa"),
    kodak!("05", 785_610, "10349e963c5c813d327852f82c1795fa4148d69fedffc4c589bee458e3ac3d53"),
    kodak!("06", 618_959, "363510303b715d4cbc384e1ce227e466b613a09e1b71ae985882bf8e7fbd9b18"),
    kodak!("07", 566_322, "b77d3f006f42414bb242222e0482e750c0fb9e5ee8d4bed2f6f11c5605fe54a4"),
    kodak!("08", 788_470, "ba23983c76b4832ee0e8af0592664756841a16779acd69f792e268fb6d13d6e7"),
    kodak!("09", 582_899, "6a4361c2fc194feb4edaa9f9a4a0620fb9943e460ac7fdf037fb0f6dd6607a7d"),
    kodak!("10", 593_463, "9dfb70f5867c29ff9ed6313683f19b3d867849e40fbc0c4c54a4a89df341cf23"),
    kodak!("11", 621_023, "7936814b58b5387fce2e4e2488b4ec830dadd95fa9520f358ddb30990b50f2b6"),
    kodak!("12", 531_024, "d78c37c2f04f23761ed2367dd77e2db584ddd4c3950833fecf89f199a8126980"),
    kodak!("13", 822_712, "bc34a3ce58dea09dce1704c997171602de90cb34d0c8503a988b77f473d39b08"),
    kodak!("14", 692_201, "55a94550ff18f3246c4074fd32b77b0c74447c26b6ad274d564d999c0450ba6e"),
    kodak!("15", 612_582, "7538cbb80cb9103606c48b806eae57d56c885c7f90b9b3be70a41160f9cbb683"),
    kodak!("16", 534_247, "a89c7268ccd4718ba424a99fc4643c572cf692ca6eae887185ceb4e9f11d2e54"),
    kodak!("17", 602_078, "37afcc89fbdcb76d9518e04b2fc011027e2f4cd14b3b2f83cefd721641a47c5b"),
    kodak!("18", 780_947, "1a9258c365988961d87a0598725b609139c303ad48a5aad6c503c3b1a87849aa"),
    kodak!("19", 671_476, "b7450b264b1b0a411390d8931b112c27905a992520fc90569dc4b920aa32bbdc"),
    kodak!("20", 492_462, "3b46c71e3b92a563820ba32936be8330c586c41f938efd94be938386aae4328a"),
    kodak!("21", 637_051, "ac958597c82073f6bb65129c68f72b651db5b9efd82e11547d07350214bc268b"),
    kodak!("22", 701_970, "1cee58eb1f2d9c7ebb254d208a03c783ce6cf2c4d8c2cf45e235dd23b4ce1b29"),
    kodak!("23", 557_596, "e3111a2fd4da24af15d6459ef9eacfe54106b38e27b4a21821b75c3f5d2d5baf"),
    kodak!("24", 706_397, "1071c68372cc5a01435c2c225a5cf7d4bb803846ec08bb6b3d6721b156d7cb96"),
];

const PIXELS: [(&str, &str); 4] = [
    ("sipi", "ebc18e4e74fe095da83e6607933e6c5123bfca2caf313eaebd98ba24704990ae"),
    ("rawzor", "e6b82de7a6910777706a4fc76d2dc9a57856b259c93c2eaf676259f877d42b68"),
    ("kodak", "262984948f420bd75b62ac7d0aff59982e621fb77abd8e58ee9986d97dd3c619"),
    ("clic", "e13a5b1455ffb65a3b424131de02d508de7ffd46847eaa77492fe9b08f64496e"),
];

const CODEC: [(&str, &str); 2] = [
    ("sipi", "4e7fdd7feeca393717a107c95a310f4099084af209eeef8fd3be506060c89e7e"),
    ("rawzor", "04b5707823338d1c780d78db639c33841ee8f12bd698be371fbbdada797157d1"),
];

const OUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/out.png");

const USAGE: &str = "haar-modem <command>
  fetch                 list the picture sets and verify what is on disk (no network)
  fetch <set>           download and verify sipi, rawzor, kodak, clic or all; 'synthetic' is made here
  send <image>          compress a picture and show what each layer adds
  send <image> <dB>     plan it for that much noise, send it as packets, and as raw pixels to compare
                        ('inf' for no noise)
                        an image is a file or a name such as bridge, 5.1.12 or kodim05
                        the result is saved to data/out.png
  send <set>            test equal against unequal protection on all of sipi, rawzor, kodak or clic
                        the receiver has to find every packet, so large sets take minutes
  check                 every bulk check, the error-rate table, then the benchmarks";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["fetch"] => fetch::validate(&MANIFEST).and_then(|()| status()),
        ["fetch", set] => fetch::validate(&MANIFEST).and_then(|()| fetch_set(set)),
        ["send", set @ ("sipi" | "rawzor" | "kodak" | "clic")] => experiment(set),
        ["send", image] => layers(image),
        ["send", image, db] => send(image, db),
        ["check"] => check(),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn items(set: &str) -> impl Iterator<Item = &'static Item> {
    static ROWS: [Item; 32] = MANIFEST;
    ROWS.iter().filter(move |i| set == "all" || i.set == set)
}

fn status() -> Result<(), String> {
    let mut bad = 0;
    for (set, role, terms) in SETS {
        println!("{set}: {role}\n  terms: {terms}");
        let (mut bytes, mut good, mut missing) = (0, 0, 0);
        for i in items(set) {
            let path = Path::new(DATA).join(set).join(i.name);
            if !path.is_file() {
                missing += 1;
                continue;
            }
            let (size, sha) = fetch::hash_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if size == i.bytes && sha == i.sha256 {
                good += 1;
                bytes += size;
            } else {
                bad += 1;
                println!("  {}: DAMAGED", i.name);
            }
        }
        if good + missing > 0 {
            println!("  on disk and verified: {good} ({bytes} bytes), not downloaded: {missing}");
        }
    }
    if bad == 0 { Ok(()) } else { Err(format!("{bad} damaged; run fetch <set> to replace them")) }
}

fn make_synthetic() -> Result<(), String> {
    let dir = Path::new(DATA).join("synthetic");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (name, pattern) in PATTERNS {
        let image = synthetic(pattern, 256, 256).ok_or("bad synthetic image")?;
        let path = dir.join(format!("{name}.pgm"));
        fs::write(&path, image.to_pgm()).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("{}", path.display());
    }
    Ok(())
}

fn arrived(items: &[&Item]) -> u64 {
    let size = |p: PathBuf| fs::metadata(p).map_or(0, |m| m.len());
    let both = |i: &&Item| {
        let done = Path::new(DATA).join(i.set).join(i.name);
        size(done.with_file_name(format!("{}.part", i.name))) + size(done)
    };
    items.iter().map(both).sum()
}

#[expect(clippy::cast_precision_loss, reason = "progress display only")]
fn show_progress(items: &[&Item], finished: &AtomicBool) {
    let (start, before) = (Instant::now(), arrived(items));
    while !finished.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(250));
        let now = arrived(items);
        let rate = now.saturating_sub(before) as f64 / start.elapsed().as_secs_f64() / 1e6;
        eprint!("\r  {:.1} MB, {rate:.1} MB/s   ", now as f64 / 1e6);
    }
    eprintln!();
}

fn fetch_set(set: &str) -> Result<(), String> {
    if set == "synthetic" || set == "all" {
        make_synthetic()?;
    }
    if set == "synthetic" {
        return Ok(());
    }
    if items(set).next().is_none() {
        let names: Vec<&str> = SETS.iter().map(|s| s.0).collect();
        return Err(format!("unknown set '{set}'; choose from {}, all", names.join(", ")));
    }
    let wanted: Vec<&Item> = items(set).collect();
    fs::create_dir_all(DATA).map_err(|e| e.to_string())?;
    let lock = File::create(Path::new(DATA).join(".lock")).map_err(|e| e.to_string())?;
    lock.try_lock().map_err(|_| "another fetch is already running")?;
    let (failed, finished) = (AtomicUsize::new(0), AtomicBool::new(false));
    let report = |i: &Item, result: Result<Outcome, Error>| {
        match result {
            Ok(Outcome::Present) => println!("{}: already here, hash matches", i.name),
            Ok(Outcome::Verified) => println!("{}: downloaded, hash matches", i.name),
            Err(e) => {
                failed.fetch_add(1, Ordering::Relaxed);
                eprintln!("{}: {e}", i.name);
            }
        }
    };
    std::thread::scope(|s| {
        if std::io::stderr().is_terminal() {
            s.spawn(|| show_progress(&wanted, &finished));
        }
        let batch = Batch { workers: WORKERS, get: &|job| fetch::run_curl(fetch::curl_command(job)) };
        fetch::fetch_all(&wanted, Path::new(DATA), &batch, &report);
        finished.store(true, Ordering::Relaxed);
    });
    let failed = failed.into_inner();
    if failed == 0 { Ok(()) } else { Err(format!("{failed} failed in {set}")) }
}

enum Packed<'a> {
    File(&'a [u8]),
    Member(Member<'a>),
}

fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

fn read_set(set: &str) -> Vec<(&'static str, Vec<u8>)> {
    let read = |i: &'static Item| Some((stem(i.name), fs::read(Path::new(DATA).join(i.set).join(i.name)).ok()?));
    items(set).filter_map(read).collect()
}

fn unpack<'a>(files: &'a [(&'a str, Vec<u8>)]) -> Option<Vec<(&'a str, Packed<'a>)>> {
    let mut list = Vec::new();
    for (name, bytes) in files {
        if bytes.starts_with(b"PK") {
            let picture = |m: &Member<'_>| !m.name.starts_with("__MACOSX") && [".png", ".pgm"].iter().any(|end| m.name.ends_with(end));
            let name = |path: &'a str| stem(path.rsplit_once('/').map_or(path, |(_, name)| name));
            list.extend(members(bytes)?.into_iter().filter(picture).map(|m| (name(m.name), Packed::Member(m))));
        } else {
            list.push((*name, Packed::File(bytes)));
        }
    }
    Some(list)
}

fn decode(packed: &Packed<'_>) -> Option<Image> {
    match packed {
        Packed::File(bytes) => Image::open(bytes),
        Packed::Member(member) => Image::open(&member.read()?),
    }
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

#[expect(clippy::needless_collect, reason = "all threads must start before the first join")]
fn decode_all(list: &[(&str, Packed<'_>)], threads: usize) -> Result<Vec<Image>, String> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        while let Some((i, (name, packed))) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, list.get(i)?))) {
            done.push((i, decode(packed).ok_or_else(|| format!("{name}: not a readable image"))));
        }
        done
    };
    let mut done: Vec<_> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).flatten().collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

fn fingerprint(list: &[(&str, Packed<'_>)], images: &[Image]) -> String {
    let mut all = Sha256::default();
    for ((name, _), image) in list.iter().zip(images) {
        all.update(format!("{name} {} {}\n", image.width(), image.height()).as_bytes());
        all.update(image.pixels());
    }
    all.finish()
}

fn find_image(name: &str) -> Result<Image, String> {
    if let Some((_, pattern)) = PATTERNS.iter().find(|p| p.0 == name) {
        return synthetic(*pattern, 256, 256).ok_or_else(|| "bad synthetic image".into());
    }
    if Path::new(name).is_file() {
        let bytes = fs::read(name).map_err(|e| format!("{name}: {e}"))?;
        return Image::open(&bytes).ok_or_else(|| format!("{name}: not a PGM, gray TIFF or RGB PNG this program reads"));
    }
    for set in ["sipi", "kodak", "rawzor", "clic"] {
        let files = read_set(set);
        let list = unpack(&files).ok_or("damaged ZIP file")?;
        if let Some((_, packed)) = list.iter().find(|(n, _)| *n == name) {
            return decode(packed).ok_or_else(|| format!("{name}: not a readable image"));
        }
    }
    Err(format!("no file or known image called '{name}'"))
}

fn channel(bytes: &[u8], db: f64, seed: u64) -> Vec<f32> {
    let (level, mut noise) = (noise_level(db), Noise::new(seed, 0));
    let (mut shaper, mut matched) = (Shaper::new(), Matched::new());
    let mut line = bytes.to_vec();
    line.extend([0; DELAY / 4]);
    let mut signal = vec![0.0; SAMPLES * BLOCK_BITS];
    let mut hiss = signal.clone();
    let mut received = vec![0.0; 8 * line.len()];
    for (bytes, received) in line.chunks(BLOCK_BITS / 8).zip(received.chunks_mut(BLOCK_BITS)) {
        let signal = &mut signal[..32 * bytes.len()];
        shaper.shape(bytes, signal);
        noise.fill(&mut hiss);
        add_noise(signal, &hiss, level);
        matched.receive(signal, received);
    }
    received.split_off(2 * DELAY)
}

fn hiss(recording: &mut [f32], db: f64, seed: u64) {
    let mut noise = vec![0.0; recording.len()];
    Noise::new(seed, 0).fill(&mut noise);
    add_noise(recording, &noise, noise_level(db));
}

fn transmit(image: &Image, db: f64, seed: u64) -> Option<Image> {
    let mut pixels = vec![0; image.pixels().len()];
    demodulate(&channel(image.pixels(), db, seed), &mut pixels);
    Image::new(image.width(), image.height(), pixels)
}

fn clean_line(sent: &Stream) -> Vec<f32> {
    let mut line = vec![0.0; 8 * sent.bytes().len()];
    modulate(sent.bytes(), &mut line);
    line
}

fn side_by_side(shown: &[&Image]) -> Option<Image> {
    let (width, height) = (shown.first()?.width(), shown.first()?.height());
    let row = |y: usize| shown.iter().flat_map(move |i| &i.pixels()[y * width..][..width]).copied();
    Image::new(shown.len() * width, height, (0..height).flat_map(row).collect())
}

const PLAN: Plan = Plan { tiles: [4, 4, 2], codes: [[Code::once(Rate::Half); 4], [Code::once(Rate::TwoThirds); 4], [Code::once(Rate::TwoThirds); 4]], steps: [7; 3], spare: true };
const GROUPS: [(Layer, usize); 3] = [(Layer::Base, 4), (Layer::Middle, 4), (Layer::Fine, 2)];

#[expect(clippy::cast_precision_loss, reason = "display only")]
fn send(name: &str, db: &str) -> Result<(), String> {
    let db: f64 = db.parse().map_err(|_| format!("'{db}' is not a number of dB; use 'inf' for no noise"))?;
    if db.is_nan() {
        return Err("Es/N0 must be a number".into());
    }
    let image = find_image(name)?;
    let study = Study::new(&image).ok_or("this picture has more than 1,024 tiles, too many for a header to number")?;
    let (plan, sent) = study.send(&image, (Air::Known(db), 0.5), Protection::Unequal).ok_or("no plan can send this picture")?;
    let mut receiver = Receiver::new(image.width(), image.height(), 0).ok_or("bad image")?;
    let air = Burst { at: 1_234.56, phase: 0.3, strength: 1.0 };
    let mut recording = vec![0.0; 8 * (sent.stream.len() / 2 + 1_000)];
    add_burst(&mut recording, (&sent.stream, 0, sent.stream.len() / 2), air);
    hiss(&mut recording, db, 1);
    let heard = listen(&mut receiver, &recording);
    let (got, raw) = (receiver.picture().image().ok_or("bad image")?, transmit(&image, db, 1).ok_or("bad image")?);
    let pixels = image.pixels().len() as f64;
    println!("{name}: {}x{} at Es/N0 {db} dB, planned for up to 0.5 symbols/pixel, packets found by the receiver\n", image.width(), image.height());
    println!("layer     code          copies  tiles  step   packets arrived");
    for (i, layer) in Layer::ALL.into_iter().enumerate() {
        let of_layer = || sent.frames.iter().filter(|(_, h)| h.layer == layer);
        let good = heard.iter().filter(|(_, r)| r.is_ok_and(|h| h.layer == layer)).count();
        if let Some((_, h)) = of_layer().next() {
            let (rate, copies, all) = (format!("{:?}", h.rate), plan.codes[i][0].copies, of_layer().count());
            println!("{:<9} {rate:<13} {copies:>6} {:>6} {:>5} {good:>9} of {all}", format!("{layer:?}"), h.each, plan.steps[i]);
        } else {
            println!("{:<9} not sent", format!("{layer:?}"));
        }
    }
    println!("\n              symbols/pixel     PSNR");
    for (what, symbols, got) in [("packets", sent.stream.len() as f64 / 2.0, &got), ("raw pixels", 4.0 * pixels, &raw)] {
        println!("{what:<13} {:>13.3} {:>5.2} dB", symbols / pixels, image.psnr(got).unwrap_or(f64::INFINITY));
    }
    println!();
    save(&side_by_side(&[&image, &got, &raw]).ok_or("too large to show")?, "original, packets, raw pixels")
}

/// Every packet as a waveform of its own, `late` samples behind the grid, so that each can get its own strength and phase.
fn waves(sent: &Sent, late: f64) -> Vec<Vec<f32>> {
    let wave = |&(at, header): &(usize, Header)| {
        let mut wave = vec![0.0; 2 * (SAMPLES * header.symbols() + 80)];
        add_burst(&mut wave, (&sent.stream, at, at + header.symbols()), Burst { at: 40.0 + late, phase: 0.0, strength: 1.0 });
        wave
    };
    sent.frames.iter().map(wave).collect()
}

/// What the air makes of packets whose first symbol is at sample 64: each gets its own phase and, if the air fades, its own
/// strength, all under noise. Also returns what each packet was multiplied by, which only a reference receiver may look at.
#[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, reason = "32 random bits fit, and signals are f32")]
fn fly(sent: &Sent, waves: &[Vec<f32>], (air, seed): (Air<'_>, u32)) -> (Vec<f32>, Vec<[f32; 2]>) {
    let mut any = Rng::new(111, seed.into());
    let mut any = || (any.below(1 << 32) as f64 + 0.5) / 2f64.powi(32);
    let mut recording = vec![0.0; 8 * (sent.stream.len() / 2 + 60)];
    let mut gains = Vec::with_capacity(waves.len());
    for ((at, _), wave) in sent.frames.iter().zip(waves) {
        let ((sin, cos), fade) = ((std::f64::consts::TAU * any()).sin_cos(), (-any().ln()).sqrt());
        let strength = if matches!(air, Air::Fading(_)) { fade } else { 1.0 };
        let [real, imag] = [cos * strength, sin * strength].map(|gain| gain as f32);
        for (out, [a, b]) in recording[2 * (24 + SAMPLES * at)..].as_chunks_mut::<2>().0.iter_mut().zip(wave.as_chunks::<2>().0) {
            *out = [out[0] + a * real - b * imag, out[1] + a * imag + b * real];
        }
        gains.push([real, imag]);
    }
    let db = match air {
        Air::Known(db) | Air::Fading(db) => db,
        Air::Unsure(all) => all[seed as usize % all.len()],
    };
    hiss(&mut recording, db, 110 << 32 | u64::from(seed));
    (recording, gains)
}

/// The mean square error over many deliveries, with lost tiles patched from their neighbours and with gray ones.
/// Then the share of tiles that arrive without each layer. Every plan hears the same noise and fades. The receiver gets
/// the recording and nothing else, so it has to find the packets.
#[expect(clippy::cast_precision_loss, reason = "a few thousand tiles")]
fn deliver(image: &Image, sent: &Sent, (air, seeds): (Air<'_>, Range<u32>)) -> Option<[f64; 5]> {
    let (mut total, count) = ([0.0; 5], f64::from(seeds.end - seeds.start));
    let waves = waves(sent, 0.37);
    for seed in seeds {
        let (recording, _) = fly(sent, &waves, (air, seed));
        let mut receiver = Receiver::new(image.width(), image.height(), 0)?;
        listen(&mut receiver, &recording);
        let tiles = receiver.picture().tiles();
        let missing = Layer::ALL.map(|layer| (0..tiles).filter(|&tile| !receiver.picture().has(layer, tile)).count() as f64 / tiles as f64);
        let [patched, gray] = [true, false].map(|patch| {
            receiver.picture().patch = patch;
            receiver.picture().image().and_then(|got| image.mean_square(&got))
        });
        let [base, middle, fine] = missing;
        total.iter_mut().zip([patched?, gray?, base, middle, fine]).for_each(|(total, new)| *total += new / count);
    }
    Some(total)
}

/// The mean and a 95% interval from resampling the pictures.
#[expect(clippy::cast_precision_loss, reason = "a handful of pictures")]
fn interval(gains: &[f64]) -> [f64; 3] {
    let (mut r, n) = (Rng::new(42, 0), gains.len() as f64);
    let mut means: Vec<f64> = (0..10_000).map(|_| gains.iter().map(|_| gains[r.below(gains.len())]).sum::<f64>() / n).collect();
    means.sort_by(f64::total_cmp);
    [gains.iter().sum::<f64>() / n, means[250], means[9_749]]
}

/// Shrinks a picture by the smallest whole number that leaves few enough tiles for a header to number.
fn numbered(image: &Image) -> Option<Image> {
    let tiles = |by: usize| (image.width() / by).div_ceil(TILE) * (image.height() / by).div_ceil(TILE);
    image.shrink((1..=image.width()).find(|&by| tiles(by) <= packet::MOST)?)
}

/// What `deliver` measures, with PSNR for errors, for each way to protect a picture.
type Scores = [[f64; 5]; 4];

/// Compares ways to protect the layers, with the same pictures, noise and airtime for each.
fn experiment(set: &str) -> Result<(), String> {
    const PLANS: [Protection; 4] = [Protection::Equal, Protection::Mixed, Protection::Unequal, Protection::Flat];
    const UNSURE: [f64; 10] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
    let images = if set == "rawzor" { tuning_pictures()? } else { decode_all(&unpack(&read_set(set)).ok_or("damaged file")?, threads())? };
    let images: Vec<Image> = images.iter().map(numbered).collect::<Option<_>>().ok_or("bad image")?;
    if images.is_empty() {
        return Err(format!("run: fetch {set}"));
    }
    let studies: Vec<Study> = images.iter().map(Study::new).collect::<Option<_>>().ok_or("bad image")?;
    let mut points: Vec<(String, Air<'_>)> = (0..=10).map(|db| (format!("{db} dB"), Air::Known(db.into()))).collect();
    points.extend([5, 10, 15].map(|db| (format!("fading {db} dB"), Air::Fading(db.into()))));
    points.push(("unsure 0-9 dB".into(), Air::Unsure(&UNSURE)));
    let points: Vec<_> = points.iter().flat_map(|(name, air)| [0.25, 0.5, 1.0].map(|budget| (name, *air, budget))).collect();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let (Some(&(_, air, budget)), image, study) = (points.get(i / images.len()), &images[i % images.len()], &studies[i % images.len()]) else {
                return Some(done);
            };
            // Each picture gets its own noise, so luck averages out over pictures. Starts are multiples of 10 for `UNSURE`.
            let (seeds, first) = (u32::try_from(200 * 65_536 / image.pixels().len()).ok()?.next_multiple_of(10).max(20), u32::try_from(1_000 * (i % images.len())).ok()?);
            let mut scores = [[0.0; 5]; 4];
            for (score, plan) in scores.iter_mut().zip(PLANS) {
                let (_, packets) = study.send(image, (air, budget), plan)?;
                let [patched, gray, missing @ ..] = deliver(image, &packets, (air, first..first + seeds))?;
                let [patched, gray] = [patched, gray].map(|error| 10.0 * (65_025.0 / error).log10());
                *score = [patched, gray, missing[0], missing[1], missing[2]];
            }
            done.push((i, scores));
        }
    };
    let mut done: Vec<_> = std::thread::scope(|s| {
        #[expect(clippy::needless_collect, reason = "all threads must start before the first join")]
        let jobs: Vec<_> = (0..threads()).map(|_| s.spawn(work)).collect();
        jobs.into_iter().map(|j| j.join().ok()?).collect::<Option<Vec<_>>>()
    })
    .ok_or("a delivery failed")?
    .concat();
    done.sort_by_key(|d| d.0);
    println!("{} pictures from {set}, PSNR in dB, 95% intervals over pictures\n", images.len());
    println!("noise          budget   equal   unequal - equal          unequal - mixed          equal - flat          unequal - equal, gray holes");
    let row = |label: &str, budget: &str, scores: &[Scores]| {
        let gain = |a: usize, b: usize, fill: usize| interval(&scores.iter().map(|s| s[a][fill] - s[b][fill]).collect::<Vec<_>>());
        let show = |[mean, low, high]: [f64; 3]| format!("{mean:+.2} [{low:+.2}, {high:+.2}]");
        let (equal, mixed, flat) = (gain(2, 0, 0), gain(2, 1, 0), gain(0, 3, 0));
        let level = interval(&scores.iter().map(|s| s[0][0]).collect::<Vec<_>>())[0];
        let win = equal[1] > 0.1 && mixed[1] > 0.1;
        println!("{label:<14} {budget:>6} {level:>7.2}   {:<24} {:<24} {:<22} {:<22} {}", show(equal), show(mixed), show(flat), show(gain(2, 0, 1)), if win { "win" } else { "" });
        u32::from(win)
    };
    let scores: Vec<Scores> = done.into_iter().map(|d| d.1).collect();
    let wins: u32 = points.iter().zip(scores.chunks(images.len())).map(|((name, _, budget), scores)| row(name, &budget.to_string(), scores)).sum();
    let share = f64::from(u32::try_from(points.len()).unwrap_or(1));
    let average = |i: usize| {
        let mut sum = [[0.0; 5]; 4];
        for scores in scores.iter().skip(i).step_by(images.len()) {
            sum.iter_mut().flatten().zip(scores.iter().flatten()).for_each(|(sum, new)| *sum += new / share);
        }
        sum
    };
    let by_picture: Vec<Scores> = (0..images.len()).map(average).collect();
    row("average", "", &by_picture);
    println!("\npicture   equal, then the gain of unequal over equal and over mixed (averages over all points)");
    for (i, [equal, mixed, unequal, _]) in by_picture.iter().enumerate() {
        println!("{:>7} {:>7.2} {:>+7.3} {:>+7.3}", i + 1, equal[0], unequal[0] - equal[0], unequal[0] - mixed[0]);
    }
    println!("\ntiles arriving without their base, middle and fine layer (unsent layers count)");
    for ((name, _, budget), scores) in points.iter().zip(scores.chunks(images.len())) {
        let share = |plan: usize| [2, 3, 4].map(|i| format!("{:>5.1}%", 100.0 * interval(&scores.iter().map(|s| s[plan][i]).collect::<Vec<_>>())[0])).join(" ");
        println!("{name:<14} {budget:>6}   equal {}   unequal {}", share(0), share(2));
    }
    println!("\nunequal protection wins {wins} of {} points", points.len());
    Ok(())
}

fn save(image: &Image, what: &str) -> Result<(), String> {
    fs::create_dir_all(DATA).and_then(|()| fs::write(OUT, image.to_png())).map_err(|e| format!("{OUT}: {e}"))?;
    println!("{what}: {OUT}");
    Ok(())
}

fn theory(db: f64) -> f64 {
    tail_probability(10f64.powf(db / 20.0))
}

fn sweep_points() -> Vec<f64> {
    (0..=14u32).map(f64::from).collect()
}

#[expect(clippy::cast_precision_loss, reason = "counts stay far below 2^53")]
fn sigma_off(errors: u64, bits: u64, db: f64) -> f64 {
    let (n, p) = (bits as f64, theory(db));
    (errors as f64 - n * p) / (n * p * (1.0 - p)).sqrt()
}

fn deep_error_rate(db: f64, blocks: u32) -> (f64, f64) {
    let (level, mut noise, mut data) = (noise_level(db), Noise::new(4, 0), Rng::new(4, 1));
    let shift = LEVEL / level;
    let (mut sent, mut drawn) = ([0.0f32; 64], [0.0f32; 64]);
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..blocks {
        let bytes = data.next().to_le_bytes();
        modulate(&bytes, &mut sent);
        noise.fill(&mut drawn);
        drawn.iter_mut().zip(&sent).for_each(|(n, s)| *n -= shift.copysign(*s));
        let mut received = sent;
        add_noise(&mut received, &drawn, level);
        let mut got = [0; 8];
        demodulate(&received, &mut got);
        let flips = u64::from_le_bytes(got) ^ u64::from_le_bytes(bytes);
        for (i, (n, s)) in drawn.iter().zip(&sent).enumerate() {
            if (flips >> i) & 1 == 0 {
                continue;
            }
            let x = f64::from(shift);
            let weight = (x * f64::from(*n) * f64::from(s.signum()) + x * x / 2.0).exp();
            sum += weight;
            squares += weight * weight;
        }
    }
    let n = 64.0 * f64::from(blocks);
    let mean = sum / n;
    let variance = squares / n - mean.powi(2);
    (mean, (variance / n).sqrt())
}

fn groups(tiles: usize, each: usize) -> impl Iterator<Item = Vec<usize>> {
    let apart = tiles.div_ceil(each);
    (0..apart).map(move |first| (first..tiles).step_by(apart).collect())
}

fn compress(sender: &mut Sender, layer: Layer, each: usize, step: u8) -> Vec<(Vec<usize>, Vec<u8>)> {
    let tiles = sender.picture().tiles();
    let pack = |tiles: Vec<usize>| {
        let mut bytes = Vec::new();
        let _ = sender.pack(&Packet { layer, step, tiles: &tiles }, &mut bytes);
        (tiles, bytes)
    };
    groups(tiles, each).map(pack).collect()
}

#[expect(clippy::cast_precision_loss, reason = "display only")]
fn layers(name: &str) -> Result<(), String> {
    const SHOWN: u8 = 7;
    let image = find_image(name)?;
    let (width, height, pixels) = (image.width(), image.height(), image.pixels().len() as f64);
    println!("{name}: {width}x{height}, bits per pixel and PSNR as each layer arrives\n");
    println!("step          base only         + middle           + fine");
    let mut shown = vec![image.clone()];
    for step in [1, 3, 5, SHOWN, 9, 11] {
        let mut sender = Sender::new(&image).ok_or("bad image")?;
        let mut receiver = Picture::blank(width, height).ok_or("bad image")?;
        let mut total = 0;
        print!("{step:>4}");
        for (layer, each) in GROUPS {
            for (tiles, bytes) in compress(&mut sender, layer, each, step) {
                receiver.unpack(&Packet { layer, step, tiles: &tiles }, &bytes).ok_or("a clean packet failed to decode")?;
                total += bytes.len();
            }
            let got = receiver.image().ok_or("bad image")?;
            print!("  {:>6.3} {:>6.2} dB", 8.0 * total as f64 / pixels, image.psnr(&got).unwrap_or(f64::INFINITY));
            if step == SHOWN {
                shown.push(got);
            }
        }
        println!();
    }
    let sheet = side_by_side(&shown.iter().collect::<Vec<_>>()).ok_or("too large to show")?;
    println!();
    save(&sheet, &format!("original, base, middle and fine at step {SHOWN}"))
}

fn tuning_pictures() -> Result<Vec<Image>, String> {
    let files = read_set("rawzor");
    let list = unpack(&files).ok_or("damaged ZIP file")?;
    let list: Vec<_> = list.into_iter().filter(|(name, _)| !name.ends_with("iso_1600")).collect();
    let small = |i: &Image| i.shrink((i.width().max(i.height()) + 450) / 900);
    let images = decode_all(&list, threads())?;
    images.iter().map(small).collect::<Option<_>>().filter(|v: &Vec<_>| !v.is_empty()).ok_or_else(|| "run: fetch rawzor".into())
}

#[expect(clippy::cast_precision_loss, reason = "counts stay far below 2^53")]
fn check_training() -> Result<(), String> {
    let Ok(images) = tuning_pictures() else {
        println!("  skip rawzor is not downloaded, so the entropy tables cannot be relearned");
        return Ok(());
    };
    // Every picture and step weighs the same, whatever its size.
    let mut counts = vec![[[1; SYMBOLS]; TABLES]; TABLE_SETS];
    let each = haar_modem::choose::on_all_cores(6 * images.len(), |job| {
        let mut sender = Sender::new(&images[job / 6])?;
        sender.counts = Some(vec![[[0; SYMBOLS]; TABLES]; TABLE_SETS]);
        let step = 3 + 2 * u8::try_from(job % 6).ok()?;
        let bytes: usize = GROUPS.iter().flat_map(|&(layer, each)| compress(&mut sender, layer, each, step)).map(|(_, bytes)| bytes.len()).sum();
        Some((bytes as u64, sender.counts?))
    });
    for (bytes, each) in each.into_iter().flatten() {
        counts.iter_mut().flatten().flatten().zip(each.iter().flatten().flatten()).for_each(|(sum, n)| *sum += (n << 30) / bytes);
    }
    // Both sets share the tables for the mean.
    for row in TABLES - 12..TABLES {
        let both = core::array::from_fn(|i| counts[0][row][i] + counts[1][row][i]);
        (counts[0][row], counts[1][row]) = (both, both);
    }
    let sizes: Vec<_> = counts.iter().map(Tables::sizes).collect();
    let bits = |set: usize, shares: &[[u16; SYMBOLS]; TABLES]| {
        let bits = |(&n, &share): (&u64, &u16)| n as f64 * (12.0 - f64::from(share).log2());
        counts[set].iter().flatten().zip(shares.iter().flatten()).map(bits).sum::<f64>()
    };
    let (new, old): (f64, f64) = (0..TABLE_SETS).map(|set| (bits(set, &sizes[set]), bits(set, &TRAINED[set].shares()))).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    let gain = 100.0 * (1.0 - new / old);
    if gain > 0.1 {
        for row in sizes.iter().flatten() {
            println!("        {row:?},");
        }
    }
    ensure(gain <= 0.1, &format!("relearning the entropy tables on {} pictures would save {gain:.3}% of their bits", images.len()))
}

struct Eye(Vec<f64>);

impl Eye {
    fn measure() -> Self {
        let mut r = Rng::new(6, 0);
        let bytes: Vec<u8> = (0..1 << 8).flat_map(|_| r.next().to_le_bytes()).collect();
        let (mut samples, mut clean) = (vec![0.0; 32 * bytes.len()], vec![0.0; 8 * bytes.len()]);
        let mut sent = clean.clone();
        modulate(&bytes, &mut sent);
        Shaper::new().shape(&bytes, &mut samples);
        Matched::new().receive(&samples, &mut clean);
        let margin = |(got, sent): (&f32, &f32)| f64::from(got * sent.signum());
        Self(clean[2 * DELAY..].iter().zip(&sent).map(margin).collect())
    }

    #[expect(clippy::cast_precision_loss, reason = "a few thousand bits")]
    fn error_rate(&self, db: f64) -> f64 {
        let level = f64::from(noise_level(db));
        self.0.iter().map(|margin| tail_probability(margin / level)).sum::<f64>() / self.0.len() as f64
    }
}

#[expect(clippy::cast_precision_loss, reason = "display only")]
fn check_error_rates() -> Result<(), String> {
    const JOBS: u64 = if cfg!(debug_assertions) { 1 << 8 } else { 1 << 11 };
    let (points, bits) = (sweep_points(), JOBS * JOB_BITS);
    let levels: Vec<f32> = points.iter().map(|&db| noise_level(db)).collect();
    let (mut worst, mut fewest) = (0.0f64, u64::MAX);
    println!("error rate, {:.1} billion bits a point; from 15 dB on, rare errors are weighted instead of counted\n", bits as f64 / 1e9);
    println!("Es/N0 dB      theory     symbols  sigma    waveform  sigma  exact waveform cost");
    let [symbols, waveform] = [Link::Symbols, Link::Waveform].map(|link| count_errors(link, &levels, JOBS, threads()));
    let eye = Eye::measure();
    for ((&db, &a), &b) in points.iter().zip(&symbols).zip(&waveform) {
        let (ideal, sigma) = (theory(db), [a, b].map(|e| sigma_off(e, bits, db)));
        worst = sigma.iter().fold(worst, |w, z| w.max(z.abs()));
        fewest = fewest.min(a).min(b);
        let [a, b] = [a, b].map(|e| e as f64 / bits as f64);
        let cost = 100.0 * (eye.error_rate(db) / ideal - 1.0);
        println!("{db:>8} {ideal:>11.4e} {a:>11.4e} {:>+6.2} {b:>11.4e} {:>+6.2} {cost:>+8.3}%", sigma[0], sigma[1]);
    }
    for db in (15..=20u32).map(f64::from) {
        let ((rate, spread), ideal) = (deep_error_rate(db, 1 << 17), theory(db));
        let z = (rate - ideal) / spread;
        worst = worst.max(z.abs());
        let cost = 100.0 * (eye.error_rate(db) / ideal - 1.0);
        println!("{db:>8} {ideal:>11.4e} {rate:>11.4e} {z:>+6.2} {:>11} {:>6} {cost:>+8.3}%", "", "");
    }
    println!();
    ensure(fewest >= 100, &format!("at least 100 errors at every counted point, fewest {fewest}"))?;
    ensure(worst < 5.0, &format!("every point agrees with theory, worst {worst:.1} sigma off"))?;
    let cost = [6.0, 14.0, 20.0].map(|db| 100.0 * (eye.error_rate(db) / theory(db) - 1.0));
    ensure(cost[0].abs() < 0.02 && cost[1].abs() < 0.1 && cost[2].abs() < 1.5, "the waveform's own cost stays tiny")
}

fn ensure(ok: bool, what: &str) -> Result<(), String> {
    println!("  {} {what}", if ok { "ok  " } else { "FAIL" });
    if ok { Ok(()) } else { Err(format!("check failed: {what}")) }
}

fn check() -> Result<(), String> {
    println!("manifest");
    ensure(fetch::validate(&MANIFEST).is_ok(), "every row is safe, HTTPS and unique")?;
    check_noise()?;
    check_bytes()?;
    check_flate()?;
    check_containers()?;
    check_images()?;
    check_codec()?;
    check_modem()?;
    check_coding()?;
    check_packets()?;
    check_sync()?;
    check_fetch()?;
    check_curl()?;
    if cfg!(debug_assertions) {
        println!("benchmarks skipped: this build has extra checks in it");
        return Ok(());
    }
    bench()
}

const EDGE: f64 = 4.0;
const BINS: usize = 64;

#[derive(Clone)]
struct Tally {
    moments: [f64; 4],
    tails: [u64; 5],
    bins: [u64; BINS + 2],
    products: [f64; 3],
    count: u64,
}

impl Tally {
    const fn new() -> Self {
        Self { moments: [0.0; 4], tails: [0; 5], bins: [0; BINS + 2], products: [0.0; 3], count: 0 }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to the bin range first")]
    fn add(&mut self, block: &[f32]) {
        for &x in block {
            let x = f64::from(x);
            let mut power = 1.0;
            for m in &mut self.moments {
                power *= x;
                *m += power;
            }
            for (k, t) in (1u32..).zip(&mut self.tails) {
                *t += u64::from(x.abs() > f64::from(k));
            }
            self.bins[((x + EDGE).mul_add(8.0, 1.0)).clamp(0.0, 65.0) as usize] += 1;
        }
        for (p, lag) in self.products.iter_mut().zip([1, 16, 32]) {
            *p += block.iter().zip(&block[lag..]).map(|(&a, &b)| f64::from(a) * f64::from(b)).sum::<f64>();
        }
        self.count += block.len() as u64;
    }

    fn merge(mut self, o: &Self) -> Self {
        self.moments.iter_mut().zip(o.moments).for_each(|(a, b)| *a += b);
        self.tails.iter_mut().zip(o.tails).for_each(|(a, b)| *a += b);
        self.bins.iter_mut().zip(o.bins).for_each(|(a, b)| *a += b);
        self.products.iter_mut().zip(o.products).for_each(|(a, b)| *a += b);
        self.count += o.count;
        self
    }
}

fn bin_probability(low: f64) -> f64 {
    let pdf = |x: f64| (-0.5 * x * x).exp() / core::f64::consts::TAU.sqrt();
    let h = 0.125 / 16.0;
    let sum: f64 = (0..=16u32)
        .map(|i| f64::from(if i == 0 || i == 16 { 1 } else { 2 + 2 * (i % 2) }) * pdf(f64::from(i).mul_add(h, low)))
        .sum();
    sum * h / 3.0
}

#[expect(clippy::cast_precision_loss, reason = "counts stay far below 2^53")]
#[expect(clippy::needless_collect, reason = "all threads must start before the first join")]
fn check_noise() -> Result<(), String> {
    const BEYOND: [f64; 5] = [
        0.317_310_507_862_914_1,
        0.045_500_263_896_358_4,
        0.002_699_796_063_260_2,
        6.334_248_366_623_98e-5,
        5.733_031_437_583_87e-7,
    ];
    println!("noise");
    let mut worst = 0.0f64;
    let mut rng = Rng::new(3, 1);
    for _ in 0..200_000 {
        let word = rng.next();
        let size = u32::try_from(word >> 33).unwrap_or(0) >> (word % 31);
        let x = f64::from(normal(size));
        let density = (-0.5 * x * x).exp() / core::f64::consts::TAU.sqrt();
        worst = worst.max(((tail_probability(x) - f64::from(size | 1) / 4_294_967_296.0) / density).abs());
    }
    ensure(worst < 1e-5, &format!("matches the exact normal curve, worst error {worst:.1e}"))?;

    let tally = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..8)
            .map(|stream| {
                s.spawn(move || {
                    let mut noise = Noise::new(2026, stream);
                    let mut block = vec![0.0; 1 << 14];
                    let mut tally = Tally::new();
                    for _ in 0..1 << 11 {
                        noise.fill(&mut block);
                        tally.add(&block);
                    }
                    tally
                })
            })
            .collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).fold(Tally::new(), |a, b| a.merge(&b))
    });
    let n = tally.count as f64;
    ensure(tally.count == 1 << 28, "268 million samples drawn")?;
    let targets = [("mean", 0.0, 1.0), ("variance", 1.0, 2.0), ("skew", 0.0, 15.0), ("fourth moment", 3.0, 96.0)];
    for ((name, want, spread), m) in targets.into_iter().zip(tally.moments) {
        let z = (m / n - want) / (spread / n).sqrt();
        ensure(z.abs() < 5.0, &format!("{name} {:.6}, {z:+.1} sigma off", m / n))?;
    }
    for ((k, p), t) in (1..).zip(BEYOND).zip(tally.tails) {
        let z = (t as f64 - n * p) / (n * p * (1.0 - p)).sqrt();
        ensure(z.abs() < 5.0, &format!("beyond {k} sigma: {t} samples, expected {:.0}, {z:+.1} sigma off", n * p))?;
    }
    for (lag, p) in [1, 16, 32].into_iter().zip(tally.products) {
        let z = p / n.sqrt();
        ensure(z.abs() < 5.0, &format!("no correlation at lag {lag}, {z:+.1} sigma off"))?;
    }
    let mut chi = 0.0;
    for (i, &count) in (0u32..).zip(&tally.bins[1..=BINS]) {
        let want = n * bin_probability(f64::from(i).mul_add(0.125, -EDGE));
        chi += (count as f64 - want).powi(2) / want;
    }
    let z = (chi - BINS as f64) / (2.0 * BINS as f64).sqrt();
    ensure(z < 5.0, &format!("shape, chi-square {chi:.0} over {BINS} bins"))
}

fn check_bytes() -> Result<(), String> {
    println!("bytes");
    let mut r = Rng::new(5, 0);
    let data: Vec<u8> = (0..100_000).map(|_| r.next().to_le_bytes()[0]).collect();
    let mut ok = true;
    for _ in 0..2_000 {
        let part = &data[..r.below(4_000)];
        let mut h = Sha256::default();
        let mut at = 0;
        while at < part.len() {
            let end = part.len().min(at + r.below(200));
            h.update(&part[at..end]);
            at = end;
        }
        let mut safe = Sha256::portable();
        safe.update(part);
        let want = safe.finish();
        ok &= h.finish() == want && hex(part) == want;
    }
    ensure(ok, "hardware SHA-256 equals the safe one however input is split, 2,000 cases")?;

    let (mut round, mut wild) = (true, 0);
    for case in 0..20_000 {
        let (w, h) = (1 + r.below(40), 1 + r.below(40));
        let image = synthetic(PATTERNS[case % PATTERNS.len()].1, w, h).ok_or("bad synthetic image")?;
        let mut file = image.to_pgm();
        round &= Image::from_pgm(&file).as_ref() == Some(&image);
        for _ in 0..=r.below(4) {
            let at = r.below(file.len().min(16));
            file[at] = r.next().to_le_bytes()[0];
        }
        file.truncate(r.below(file.len() + 1));
        wild += u32::from(Image::from_pgm(&file).is_some());
    }
    ensure(round, "PGM round trip, 20,000 images")?;
    ensure(true, &format!("20,000 damaged PGM files, no crash, {wild} still valid"))
}

fn check_flate() -> Result<(), String> {
    println!("checksums and hostile input");
    let mut r = Rng::new(9, 0);
    let data: Vec<u8> = (0..100_000).map(|_| r.next().to_le_bytes()[0] | 0xF0).collect();
    let (mut same, mut sums) = (true, true);
    for _ in 0..5_000 {
        let from = r.below(data.len());
        let part = &data[from..data.len().min(from + r.below(12_000))];
        same &= crc32(part) == crc32_portable(part);
        let (a, b) = part.iter().fold((1, 0), |(a, b), &x| ((a + u32::from(x)) % 65_521, (b + a + u32::from(x)) % 65_521));
        sums &= adler32(part) == (b << 16) | a;
    }
    ensure(same, "carry-less CRC-32 equals the table, 5,000 cases")?;
    ensure(sums, "Adler-32 equals the plain definition, 5,000 cases")?;
    let mut out = vec![0; 5_000];
    let mut lucky = 0;
    for _ in 0..200_000 {
        let mut junk = [0u8; 64];
        junk.as_chunks_mut::<8>().0.iter_mut().for_each(|b| *b = r.next().to_le_bytes());
        let size = r.below(64);
        lucky += u32::from(inflate(&junk[..size], &mut out[..r.below(200)]).is_some());
    }
    ensure(true, &format!("200,000 random deflate streams, no crash, {lucky} happened to be valid"))
}

fn damage(r: &mut Rng, bytes: &mut Vec<u8>) {
    for _ in 0..=r.below(3) {
        let at = r.below(bytes.len());
        bytes[at] = [0, 1, 0x7F, 0xFF, r.next().to_le_bytes()[0]][r.below(5)];
    }
    if r.below(8) == 0 {
        bytes.truncate(1 + r.below(bytes.len()));
    }
}

fn small_png(header: &[u8], packed: &[u8]) -> Vec<u8> {
    let mut file = b"\x89PNG\r\n\x1A\n".to_vec();
    for (kind, data) in [(b"IHDR", header), (b"IDAT", packed), (b"IEND", &[])] {
        let body = [kind, data].concat();
        file.extend(u32::try_from(data.len()).unwrap_or(0).to_be_bytes());
        file.extend(&body);
        file.extend(crc32(&body).to_be_bytes());
    }
    file
}

fn small_tiff() -> Vec<u8> {
    let mut file = b"MM\0*\0\0\0\x44".to_vec();
    file.extend(0..60);
    file.extend([0, 8]);
    for (tag, value) in [(256u16, 10u32), (257, 6), (258, 8), (259, 1), (262, 1), (273, 8), (277, 1), (279, 60)] {
        file.extend(tag.to_be_bytes());
        file.extend([0, 4, 0, 0, 0, 1]);
        file.extend(value.to_be_bytes());
    }
    file
}

fn small_zip(name: &[u8], data: &[u8]) -> Vec<u8> {
    let long = |n: usize| u32::try_from(n).unwrap_or(0).to_le_bytes();
    let sizes = [crc32(data).to_le_bytes(), long(data.len()), long(data.len()), long(name.len())].concat();
    let local = [b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0", &sizes[..], name, data].concat();
    let central = [b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0", &sizes[..], &[0; 14], name].concat();
    let end = [b"PK\x05\x06\0\0\0\0\x01\0\x01\0", &long(central.len())[..], &long(local.len()), &[0; 2]].concat();
    [local, central, end].concat()
}

fn check_containers() -> Result<(), String> {
    println!("damaged picture files and archives");
    let mut r = Rng::new(11, 0);
    let raw: Vec<u8> = (0..52u8).map(|i| if i % 13 == 0 { i / 13 + 1 } else { i.wrapping_mul(37) }).collect();
    let packed = [&[0x78, 1, 1, 52, 0, 203, 255], &raw[..], &adler32(&raw).to_be_bytes()].concat();
    let header = [0, 0, 0, 4, 0, 0, 0, 4, 8, 2, 0, 0, 0];
    let (tiff, png) = (small_tiff(), small_png(&header, &packed));
    let zip = small_zip(b"a.png", &png);
    let unzip = |file: &[u8]| Image::open(&members(file)?.first()?.read()?);
    let good = Image::open(&png).is_some() && Image::open(&tiff).is_some() && unzip(&zip) == Image::open(&png);
    ensure(good, "the undamaged PNG, TIFF and ZIP open")?;
    let mut lucky = [0; 3];
    for _ in 0..200_000 {
        let mut file = tiff.clone();
        damage(&mut r, &mut file);
        lucky[0] += u32::from(Image::open(&file).is_some());
        let (mut header, mut packed) = (header.to_vec(), packed.clone());
        let hurt = if r.below(2) == 0 { &mut header } else { &mut packed };
        damage(&mut r, hurt);
        lucky[1] += u32::from(Image::open(&small_png(&header, &packed)).is_some());
        let mut file = zip.clone();
        damage(&mut r, &mut file);
        lucky[2] += u32::from(unzip(&file).is_some());
    }
    let [tiff, png, zip] = lucky;
    ensure(true, &format!("200,000 damaged files of each kind, no crash; {tiff} TIFF, {png} PNG, {zip} ZIP still valid"))
}

fn check_images() -> Result<(), String> {
    println!("image files");
    for (set, want) in PIXELS {
        let files = read_set(set);
        if files.len() != items(set).count() {
            println!("  skip {set} is not downloaded");
            continue;
        }
        let list = unpack(&files).ok_or("damaged ZIP file")?;
        let images = decode_all(&list, threads())?;
        ensure(fingerprint(&list, &images) == want, &format!("{set}: {} images match Pillow pixel for pixel", images.len()))?;
    }
    let files = read_set("kodak");
    let Some(at) = files.first().and_then(|f| f.1.windows(4).position(|w| w == b"IDAT")) else { return Ok(()) };
    let good = &files[0].1[at + 6..][..3_000];
    let mut r = Rng::new(10, 0);
    let mut out = vec![0; 1 << 14];
    let mut lucky = 0;
    for _ in 0..50_000 {
        let mut bad = good.to_vec();
        for _ in 0..=r.below(4) {
            let i = r.below(bad.len());
            bad[i] = r.next().to_le_bytes()[0];
        }
        bad.truncate(r.below(bad.len() + 1));
        lucky += u32::from(inflate(&bad, &mut out).is_some());
    }
    ensure(true, &format!("50,000 damaged pieces of a real PNG, no crash, {lucky} still valid"))
}

fn codec_fingerprint(images: &[Image], start: fn(&Image) -> Option<Sender>) -> Option<String> {
    let one = |image: &Image| {
        let mut hash = Sha256::default();
        for step in 0..STEPS {
            let mut sender = start(image)?;
            sender.spare = step % 2 == 1;
            for (layer, each) in GROUPS {
                for (_, bytes) in compress(&mut sender, layer, each, step) {
                    hash.update(&u32::try_from(bytes.len()).ok()?.to_le_bytes());
                    hash.update(&bytes);
                }
                hash.update(sender.picture().image()?.pixels());
            }
        }
        Some(hash.finish())
    };
    Some(hex(std::thread::scope(|s| {
        #[expect(clippy::needless_collect, reason = "collecting starts every thread before the first join")]
        let jobs: Vec<_> = images.iter().map(|image| s.spawn(move || one(image))).collect();
        jobs.into_iter().map(|j| j.join().ok()?).collect::<Option<String>>()
    })?.as_bytes()))
}

fn check_frozen() -> Result<(), String> {
    let files = read_set("sipi");
    let sipi = decode_all(&unpack(&files).ok_or("damaged ZIP file")?, threads())?;
    for ((set, want), images) in CODEC.into_iter().zip([sipi, tuning_pictures().unwrap_or_default()]) {
        if images.is_empty() {
            println!("  skip {set} is not downloaded");
            continue;
        }
        let same = [Sender::new, Sender::portable].map(|start| codec_fingerprint(&images, start).as_deref() == Some(want));
        ensure(same == [true; 2], &format!("{set}: every packet and picture at all 16 steps is the same as ever, fast and portable"))?;
    }
    Ok(())
}

fn check_codec() -> Result<(), String> {
    println!("picture codec");
    let mut r = Rng::new(12, 0);
    for round in 0..600 {
        let (width, height) = (1 + r.below(130), 1 + r.below(130));
        let mut noise = |low: u8| (0..width * height).map(|_| r.next().to_le_bytes()[0] | low).collect::<Vec<u8>>();
        let image = match round % 3 {
            0 => Image::new(width, height, noise(0)),
            1 => Image::new(width, height, noise(127).iter().map(|&v| if v > 127 { 255 } else { 0 }).collect()),
            _ => synthetic(PATTERNS[round % 8].1, width, height),
        };
        let image = image.ok_or("bad image")?;
        let [mut sender, mut plain] = [Sender::new(&image).ok_or("bad image")?, Sender::portable(&image).ok_or("bad image")?];
        (sender.spare, plain.spare) = (round % 2 == 1, round % 2 == 1);
        let mut receiver = [Picture::blank(width, height).ok_or("bad image")?, Picture::portable(width, height).ok_or("bad image")?];
        for layer in Layer::ALL {
            let step = u8::try_from(r.below(usize::from(STEPS))).unwrap_or(0);
            let each = 1 + r.below(8);
            let packets = compress(&mut sender, layer, each, step);
            if packets != compress(&mut plain, layer, each, step) {
                return ensure(false, "fast and portable packets are the same");
            }
            for (tiles, bytes) in packets {
                let mut late = [Picture::blank(width, height).ok_or("bad image")?, Picture::portable(width, height).ok_or("bad image")?];
                let keep = r.below(4) > 0;
                for target in if keep { &mut receiver } else { &mut late } {
                    target.unpack(&Packet { layer, step, tiles: &tiles }, &bytes).ok_or("a clean packet failed to decode alone")?;
                }
            }
        }
        if sender.picture().image() != plain.picture().image() || receiver[0].image() != receiver[1].image() {
            return ensure(false, "fast and portable pictures are the same");
        }
    }
    ensure(true, "600 random pictures: fast equals portable, packets decode alone, a quarter of them missing")?;
    let image = synthetic(PATTERNS[7].1, 128, 64).ok_or("bad image")?;
    let mut sender = Sender::new(&image).ok_or("bad image")?;
    sender.spare = true;
    let clean: Vec<_> = GROUPS.iter().map(|&(layer, each)| (layer, compress(&mut sender, layer, each, 6))).collect();
    let mut targets = [Picture::blank(128, 64).ok_or("bad image")?, Picture::portable(128, 64).ok_or("bad image")?];
    let mut fooled = [0u32; 2];
    for round in 0..600_000 {
        let (layer, packets) = &clean[round % 3];
        let (tiles, bytes) = &packets[r.below(packets.len())];
        let mut hurt = bytes.clone();
        if round % 2 == 0 {
            for _ in 0..=r.below(3) {
                let at = r.below(8 * hurt.len());
                hurt[at / 8] ^= 1 << (at % 8);
            }
        } else {
            hurt = (0..r.below(400)).map(|_| r.next().to_le_bytes()[0]).collect();
        }
        let [a, b] = targets.each_mut().map(|t| t.unpack(&Packet { layer: *layer, step: 6, tiles }, &hurt));
        if a != b {
            return ensure(false, "fast and portable refuse the same packets");
        }
        fooled[round % 2] += u32::from(hurt != *bytes && a.is_some());
    }
    ensure(targets[0].image() == targets[1].image(), "fast and portable end with the same picture")?;
    let [bent, garbage] = fooled.map(|n| f64::from(n) / 3000.0);
    ensure(
        bent < 10.0 && garbage < 1.0,
        &format!("300,000 damaged packets and 300,000 of noise, no crash; {bent:.2}% and {garbage:.2}% need the CRC"),
    )?;
    check_frozen()?;
    check_training()
}

fn check_modem() -> Result<(), String> {
    println!("modem");
    let mut clean = true;
    for (_, pattern) in PATTERNS {
        for (w, h) in [(256, 256), (1, 1), (33, 7)] {
            let image = synthetic(pattern, w, h).ok_or("bad synthetic image")?;
            clean &= transmit(&image, f64::INFINITY, 1).as_ref() == Some(&image);
        }
    }
    ensure(clean, "every test image survives a noiseless waveform byte for byte")?;
    let levels: Vec<f32> = sweep_points().into_iter().map(noise_level).collect();
    for link in [Link::Symbols, Link::Waveform] {
        let same = count_errors(link, &levels, 16, 3) == count_errors(link, &levels, 16, 16);
        ensure(same, &format!("{link:?}: same error counts on any number of threads"))?;
    }
    check_error_rates()
}

fn random_bytes(r: &mut Rng, out: &mut [u8]) {
    for chunk in out.chunks_mut(8) {
        chunk.copy_from_slice(&r.next().to_le_bytes()[..chunk.len()]);
    }
}

fn count_on_all_threads(work: impl Fn(u64) -> u64 + Sync) -> u64 {
    std::thread::scope(|s| {
        let work = &work;
        #[expect(clippy::needless_collect, reason = "all threads must start before the first join")]
        let jobs: Vec<_> = (0..16).map(|stream| s.spawn(move || work(stream))).collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).sum()
    })
}

fn coded_failures(rate: Rate, db: f64, (packets, bytes): (u64, usize)) -> [u64; 2] {
    let silent = AtomicUsize::new(0);
    let failed = count_on_all_threads(|stream| {
        let (mut noise, mut r) = (Noise::new(20, stream), Rng::new(21, stream));
        let mut decoder = Decoder::default();
        let mut sent = vec![vec![0; bytes + 2]; usize::try_from(packets / 16).unwrap_or(0)];
        let count = rate.coded_bits(bytes + 2);
        let (mut hiss, mut soft) = (vec![0.0; count], vec![0; count]);
        let mut failed = 0;
        for sent in sent.chunks_mut(LANES) {
            for data in &mut *sent {
                random_bytes(&mut r, &mut data[..bytes]);
                let crc = crc16(&data[..bytes]).to_le_bytes();
                data[bytes..].copy_from_slice(&crc);
                let mut stream = Stream::default();
                encode(data, rate, &mut stream);
                let mut line = clean_line(&stream);
                noise.fill(&mut hiss);
                add_noise(&mut line, &hiss, noise_level(db));
                soften(&line[..count], rate, &mut soft);
                decoder.load(&soft, rate, bytes + 2);
            }
            decoder.run();
            for (lane, data) in sent.iter().enumerate() {
                let (got, good) = decoder.read(lane);
                if got != data {
                    failed += 1;
                    silent.fetch_add(usize::from(good), Ordering::Relaxed);
                }
            }
        }
        failed
    });
    [failed, silent.into_inner() as u64]
}

#[expect(clippy::cast_precision_loss, reason = "counts stay far below 2^53")]
fn check_coding() -> Result<(), String> {
    println!("error correction");
    let jobs: Vec<(Rate, usize)> = Rate::ALL.into_iter().flat_map(|rate| (2..=rate.longest()).map(move |bytes| (rate, bytes))).collect();
    let failed = count_on_all_threads(|stream| {
        let (mut r, mut decoder, mut failed) = (Rng::new(22, stream), Decoder::default(), 0);
        for batch in jobs.iter().skip(usize::try_from(stream).unwrap_or(0)).step_by(16).collect::<Vec<_>>().chunks(LANES) {
            let sent = batch.iter().map(|&&(rate, bytes)| {
                let mut data = vec![0; bytes];
                random_bytes(&mut r, &mut data[..bytes - 2]);
                let crc = crc16(&data[..bytes - 2]).to_le_bytes();
                data[bytes - 2..].copy_from_slice(&crc);
                let mut stream = Stream::default();
                encode(&data, rate, &mut stream);
                let mut soft = vec![0; stream.len()];
                soften(&clean_line(&stream)[..stream.len()], rate, &mut soft);
                decoder.load(&soft, rate, bytes);
                data
            });
            let sent: Vec<_> = sent.collect();
            decoder.run();
            failed += sent.iter().enumerate().filter(|(place, data)| decoder.read(*place) != (&data[..], true)).count() as u64;
        }
        failed
    });
    ensure(failed == 0, &format!("all {} pairs of rate and length come back exactly without noise", jobs.len()))?;
    println!("\ncode           Es/N0 dB   packets lost, 100 bytes");
    let (packets, mut planned) = (384_000, true);
    for (rate, db) in Rate::ALL.into_iter().zip([-3.2, -0.5, 1.3, 3.3, 5.3]) {
        let lost = coded_failures(rate, db, (packets, 98))[0] as f64 / packets as f64;
        println!("{:<14} {db:>8} {:>13.2}% +-{:.2}", format!("{rate:?}"), 100.0 * lost, 196.0 * (lost * (1.0 - lost) / packets as f64).sqrt());
        planned &= (lost - choose::loss(rate, 100, db)).abs() < 0.04;
    }
    println!();
    ensure(planned, "about one packet in ten is lost at each planned noise level, as the chooser expects")?;
    let tried = 3_200_000;
    let [wrong, silent] = coded_failures(Rate::Half, -20.0, (tried, 6));
    let want = wrong as f64 * 8.0 / 65_536.0;
    ensure(
        (silent as f64 - want).abs() < 5.0 * want.sqrt(),
        &format!("the CRC missed {silent} of {wrong} hopeless packets; eight guesses at 1 in 65,536 each would be {want:.0}"),
    )
}

fn check_packets() -> Result<(), String> {
    println!("packets");
    let mut r = Rng::new(23, 0);
    for round in 0..200 {
        let (width, height) = (1 + r.below(200), 1 + r.below(200));
        let image = synthetic(PATTERNS[round % 8].1, width, height).ok_or("bad image")?;
        let mut any = || u8::try_from(r.below(16)).unwrap_or(0);
        let tiles = [0; 3].map(|_: u8| 1 << (any() % 6));
        let plan = Plan { tiles, codes: [0; 3].map(|_: u8| [Code::once(Rate::ALL[usize::from(any()) % 5]); 4]), steps: [0; 3].map(|_: u8| any()), spare: any() % 2 == 1 };
        let number = any();
        let sent = packet::send(&image, number, &plan).ok_or("the picture was refused")?;
        let line = channel(sent.stream.bytes(), f64::INFINITY, 1);
        let mut receiver = Receiver::new(width, height, number).ok_or("bad image")?;
        let mut same = receiver.receive_all(&line, &sent.starts()).iter().zip(&sent.frames).all(|(got, (_, h))| *got == Ok(*h));
        let (mut codec, mut tiles) = (Sender::new(&image).ok_or("bad image")?, Vec::new());
        for &(_, h) in &sent.frames {
            h.tiles(codec.picture(), &mut tiles).ok_or("bad group")?;
            let _ = codec.pack(&Packet { layer: h.layer, step: h.step, tiles: &tiles }, &mut Vec::new());
        }
        same &= receiver.picture().image() == codec.picture().image();
        if !same {
            return ensure(false, "a clean waveform delivers every packet");
        }
    }
    ensure(true, "200 random pictures, packet sizes, rates and steps cross a clean waveform exactly as the codec made them")?;

    let image = synthetic(PATTERNS[7].1, 256, 256).ok_or("bad image")?;
    let sent = packet::send(&image, 3, &PLAN).ok_or("the picture was refused")?;
    let line = clean_line(&sent.stream);
    let mut full = Receiver::new(256, 256, 3).ok_or("bad image")?;
    full.receive_all(&line, &sent.starts());
    let whole = full.picture().image();
    let mut kinds = [0u32; 6];
    for round in 0..60_000 {
        let (at, header) = sent.frames[r.below(sent.frames.len())];
        let mut hurt = line[2 * at..][..2 * header.symbols()].to_vec();
        let (from, to) = [(0, hurt.len()), (HEADER_AT, PAYLOAD_AT), (PAYLOAD_AT, hurt.len())][round % 3];
        let values = [0.0, 9.0, -9.0, f32::NAN, f32::INFINITY, f32::MIN];
        for _ in 0..=r.below(to - from) {
            hurt[from + r.below(to - from)] = values[r.below(6)];
        }
        if r.below(8) == 0 {
            hurt.truncate(r.below(hurt.len()));
        }
        let kind = match full.receive(&hurt) {
            Ok(got) => usize::from(got == header),
            Err(Lost::Short) => 2,
            Err(Lost::Header) => 3,
            Err(Lost::Payload(_)) => 4,
            Err(Lost::Stranger | Lost::Codec(_)) => 5,
        };
        kinds[kind] += 1;
    }
    ensure(kinds == [0, 1_512, 6_342, 35_215, 16_925, 6], &format!("60,000 wrecked packets as wrong, fine, short, bad header, bad payload, other: {kinds:?}"))?;
    ensure(full.picture().image() == whole, "and none of them changed the picture")?;

    for (db, copies, fading) in [(-1.7, 2, false), (-3.5, 3, false), (2.0, 2, true), (2.0, 3, true)] {
        let (lost, [most, planned, least]) = copies_lost(&image, copies, (db, fading)).ok_or("bad image")?;
        let what = if fading { "fading around" } else { "steady noise at" };
        let text = format!("{copies} added copies, {what} {db} dB: {lost:.2}% lost, the chooser expects {planned:.2}%");
        ensure((least..=most).contains(&lost), &format!("{text}, {least:.2} to {most:.2}% within 0.15 dB"))?;
    }

    let lost = header_failures(-2.0, 100_000);
    ensure(lost < 1_000, &format!("the header survives -2 dB: {lost} of 100,000 lost"))?;
    check_holes()
}

/// The share of packets lost for good when everything is sent `copies` times, and the chooser's guess, in percent, for 0.15 dB
/// more noise, for the real noise, and for 0.15 dB less.
#[expect(clippy::cast_precision_loss, reason = "a few thousand packets")]
fn copies_lost(image: &Image, copies: u8, (db, fading): (f64, bool)) -> Option<(f64, [f64; 3])> {
    let plan = Plan { tiles: [2, 0, 0], codes: [[Code { rate: Rate::Half, copies }; 4]; 3], steps: [7; 3], spare: false };
    let sent = packet::send(image, 0, &plan)?;
    let (clean, starts) = (clean_line(&sent.stream), sent.starts());
    let count = starts.len() / usize::from(copies);
    let fades = if fading { choose::fades(db) } else { vec![db] };
    let planned = [-0.15, 0.0, 0.15].map(|off| {
        let strengths = choose::strengths(&fades.iter().map(|db| db + off).collect::<Vec<_>>(), copies);
        let guess = |&(_, h): &(usize, Header)| strengths.iter().map(|&(db, chance)| chance * choose::loss(h.rate, usize::from(h.bytes) + 2, db)).sum::<f64>();
        100.0 * sent.frames[..count].iter().map(guess).sum::<f64>() / count as f64
    });
    let lost = count_on_all_threads(|stream| {
        let (mut r, mut noise, mut hiss) = (Rng::new(27, stream), Noise::new(28, stream), vec![0.0; clean.len()]);
        let once = |_: u32| {
            let mut line = clean.clone();
            noise.fill(&mut hiss);
            for (at, header) in &sent.frames {
                let part = 2 * at..2 * (at + header.symbols());
                add_noise(&mut line[part.clone()], &hiss[part], noise_level(fades[r.below(fades.len())]));
            }
            let Some(mut receiver) = Receiver::new(image.width(), image.height(), 0) else { return u64::MAX };
            let results = receiver.receive_all(&line, &starts);
            (0..count).filter(|i| results.iter().skip(*i).step_by(count).all(Result::is_err)).count() as u64
        };
        (0..20).map(once).sum()
    });
    Some((100.0 * lost as f64 / (320 * count) as f64, planned))
}

fn header_failures(db: f64, count: u64) -> u64 {
    count_on_all_threads(|stream| {
        let Some(image) = synthetic(PATTERNS[0].1, 32, 32) else { return u64::MAX };
        let (Some(sent), Some(mut receiver)) = (packet::send(&image, 0, &PLAN), Receiver::new(32, 32, 0)) else { return u64::MAX };
        let line = clean_line(&sent.stream);
        let (mut noise, mut hiss) = (Noise::new(24, stream), vec![0.0; PAYLOAD_AT]);
        let once = |_: &u64| {
            let mut heard = line[..PAYLOAD_AT].to_vec();
            noise.fill(&mut hiss);
            add_noise(&mut heard, &hiss, noise_level(db));
            receiver.receive(&heard) != Err(Lost::Short)
        };
        (0..count / 16).filter(once).count() as u64
    })
}

/// Packets with random gaps, phases and strengths, and where each one starts.
#[expect(clippy::cast_precision_loss, reason = "positions stay far below 2^53")]
fn scatter(sent: &Sent, r: &mut Rng) -> (Vec<f32>, Vec<f64>) {
    let mut any = |range: u32| f64::from(u32::try_from(r.below(1 << 20)).unwrap_or(0)) / f64::from(1 << 20) * f64::from(range);
    let mut recording = vec![0.0; 2 * (2 * sent.stream.len() + 200 * sent.frames.len() + 200)];
    let (mut at, mut places) = (33.0 + any(100), Vec::new());
    for &(start, header) in &sent.frames {
        let burst = Burst { at, phase: any(1), strength: 0.3 + 0.9 * any(3) };
        add_burst(&mut recording, (&sent.stream, start, start + header.symbols()), burst);
        places.push(at);
        // A quarter of the packets follow each other without a gap.
        at += (4 * header.symbols()) as f64 + (any(200) - 50.0).max(0.0);
    }
    (recording, places)
}

#[expect(clippy::cast_precision_loss, reason = "counts stay far below 2^53")]
fn check_sync() -> Result<(), String> {
    println!("finding packets");
    let bars = [0.05f32, 0.0716, 0.138, 0.1997];
    let counts = bars.map(|_| AtomicUsize::new(0));
    let (rounds, positions) = (64, 1 << 16);
    count_on_all_threads(|stream| {
        let (mut noise, mut rail) = (Noise::new(30, stream), vec![0.0; 2 * (positions + 63)]);
        for _ in 0..rounds {
            noise.fill(&mut rail);
            let fits = fits(&rail, positions);
            for (bar, count) in bars.iter().zip(&counts) {
                count.fetch_add(fits.iter().filter(|fit| *fit > bar).count(), Ordering::Relaxed);
            }
        }
        0
    });
    let tried = (16 * rounds * positions) as f64;
    for (bar, count) in bars.into_iter().zip(counts) {
        let (got, want) = (count.into_inner() as f64, tried * (1.0 - f64::from(bar)).powi(62));
        ensure((got - want).abs() < 5.0 * want.sqrt(), &format!("noise beats a bar of {bar} at {got} of {tried} positions, the formula says {want:.0}"))?;
    }

    let image = synthetic(PATTERNS[7].1, 256, 256).ok_or("bad image")?;
    let fake = count_on_all_threads(|stream| {
        let Some(mut receiver) = Receiver::new(256, 256, 0) else { return 1 };
        let mut recording = vec![0.0; 1 << 22];
        hiss(&mut recording, 0.0, 31 + stream);
        let accepted = listen(&mut receiver, &recording).iter().filter(|heard| heard.1.is_ok()).count() as u64;
        accepted + u64::from(receiver.picture().has(Layer::Base, 0))
    });
    ensure(fake == 0, "34 million samples of pure noise hold no packets")?;

    let failed = count_on_all_threads(|stream| {
        let mut r = Rng::new(32, stream);
        let once = |round: usize| {
            let (width, height) = (1 + r.below(150), 1 + r.below(150));
            let code = Code { rate: Rate::ALL[r.below(5)], copies: u8::try_from(1 + r.below(3)).ok()? };
            let image = synthetic(PATTERNS[round % 8].1, width, height)?;
            let sent = packet::send(&image, 5, &Plan { tiles: [1 << r.below(5); 3], codes: [[code; 4]; 3], steps: [7; 3], spare: true })?;
            let (mut recording, places) = scatter(&sent, &mut r);
            let mut receiver = Receiver::new(width, height, 5)?;
            let heard = listen(&mut receiver, &recording);
            let mut fine = heard.len() == places.len();
            for ((at, got), (place, (_, header))) in heard.iter().zip(places.iter().zip(&sent.frames)) {
                fine &= (at - place).abs() < 0.2 && *got == Ok(*header);
            }
            let mut told = Receiver::new(width, height, 5)?;
            told.receive_all(&clean_line(&sent.stream), &sent.starts());
            fine &= receiver.picture().image() == told.picture().image();
            // Wreck one packet: the ones around it must still be found.
            let hit = r.below(places.len());
            let a = (0..recording.len() / 2).find(|&a| a as f64 >= places[hit])?;
            let b = a + 4 * sent.frames[hit].1.symbols();
            let mut noise = vec![0.0; 2 * (b - a)];
            Noise::new(33, r.next()).fill(&mut noise);
            recording[2 * a..2 * b].copy_from_slice(&noise);
            let after = listen(&mut Receiver::new(width, height, 5)?, &recording);
            let found = |place: &f64| after.iter().any(|(at, got)| (at - place).abs() < 0.5 && got.is_ok());
            fine &= places.iter().enumerate().all(|(i, place)| i == hit || found(place));
            Some(fine)
        };
        (0..12).map(once).filter(|ok| *ok != Some(true)).count() as u64
    });
    ensure(failed == 0, &format!("192 recordings with gaps, odd timing, phases and strengths: every packet found, and after a wrecked one too ({failed} failed)"))?;

    let missed = count_on_all_threads(|stream| {
        let (mut noise, mut rail) = (Noise::new(34, stream), [0.0; 128]);
        let once = |_: &u32| {
            noise.fill(&mut rail);
            for (pair, bit) in rail.as_chunks_mut::<2>().0.iter_mut().zip(PREAMBLE) {
                let sign = if *bit == b'1' { -LEVEL } else { LEVEL };
                *pair = pair.map(|noise| noise * noise_level(-2.0) + sign);
            }
            fits(&rail, 1)[0] < 0.138
        };
        (0..20_000).filter(once).count() as u64
    });
    ensure(missed < 320, &format!("at -2 dB, {missed} of 320,000 preambles stay under the bar"))?;
    check_found(&image)
}

/// What it costs to find the packets instead of being told where they are, with which phase and how strong.
/// Both receivers hear the same recordings.
#[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, reason = "a few thousand recordings, and signals are f32")]
fn check_found(image: &Image) -> Result<(), String> {
    let study = Study::new(image).ok_or("bad image")?;
    println!("\nEs/N0          packets lost, told and found   PSNR, told and found");
    let (mut steady, mut fading) = (0.0f64, 0.0f64);
    let points = [-1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 6.0].map(Air::Known).into_iter().chain([5.0, 10.0, 15.0].map(Air::Fading));
    for air in points {
        let (_, sent) = study.send(image, (air, 0.5), Protection::Unequal).ok_or("no plan")?;
        let rounds = if matches!(air, Air::Fading(_)) { 100 } else { 25 };
        let waves = waves(&sent, 0.0);
        let totals = std::sync::Mutex::new([0.0; 4]);
        count_on_all_threads(|stream| {
            for round in 0..rounds {
                let (recording, gains) = fly(&sent, &waves, (air, 16 * round + stream as u32));
                let (Some(mut told), Some(mut found)) = (Receiver::new(256, 256, 0), Receiver::new(256, 256, 0)) else { return 1 };
                let mut line = vec![0.0; recording.len() / 4];
                Matched::new().receive(&recording, &mut line);
                let line = &mut line[2 * (16 + 8)..];
                for ((at, header), [real, imag]) in sent.frames.iter().zip(gains) {
                    let power = real * real + imag * imag;
                    for [a, b] in line[2 * at..2 * (at + header.symbols())].as_chunks_mut::<2>().0 {
                        (*a, *b) = ((*a * real + *b * imag) / power, (*b * real - *a * imag) / power);
                    }
                }
                let got = told.receive_all(line, &sent.starts()).iter().filter(|r| r.is_ok()).count();
                let heard = listen(&mut found, &recording).iter().filter(|h| h.1.is_ok()).count();
                let error = |r: &mut Receiver| r.picture().image().and_then(|got| image.mean_square(&got)).unwrap_or(f64::NAN);
                let new = [got as f64, heard as f64, error(&mut told), error(&mut found)];
                if let Ok(mut totals) = totals.lock() {
                    totals.iter_mut().zip(new).for_each(|(total, new)| *total += new / f64::from(16 * rounds));
                }
            }
            0
        });
        let [told, found, a, b] = totals.into_inner().map_err(|_| "a thread failed")?;
        let lost = |got: f64| 100.0 - 100.0 * got / sent.frames.len() as f64;
        let [a, b] = [a, b].map(|error| 10.0 * (65_025.0 / error).log10());
        let (name, worst) = match air {
            Air::Fading(db) => (format!("fading {db} dB"), &mut fading),
            Air::Known(db) if db >= 2.0 => (format!("{db} dB"), &mut steady),
            Air::Known(db) => (format!("{db} dB"), &mut 0.0),
            Air::Unsure(_) => continue,
        };
        *worst = worst.max(a - b);
        println!("{name:<13} {:>14.2}% {:>6.2}% {a:>14.2} {b:>7.2} dB", lost(told), lost(found));
    }
    println!();
    // 8,000 recordings put the cost at 3 dB at 0.13 dB, give or take 0.08. The goal was 0.1.
    ensure(steady < 0.25, &format!("from 2 dB up, finding the packets costs at most 0.25 dB (worst {steady:.2})"))?;
    ensure(fading < 0.5, &format!("under fading, finding the packets costs at most 0.5 dB (worst {fading:.2})"))
}

fn check_holes() -> Result<(), String> {
    let (mut list, mut better) = (Vec::new(), true);
    for name in ["clouds", "ramp"] {
        let image = find_image(name)?;
        let mut got = [0.0; 3];
        for (i, got) in got.iter_mut().enumerate() {
            let sent = packet::send(&image, 0, &packet::Plan { spare: i == 2, ..PLAN }).ok_or("the picture was refused")?;
            let mut receiver = Receiver::new(256, 256, 0).ok_or("bad image")?;
            let starts: Vec<usize> = sent.frames.iter().filter(|(_, h)| h.group % 8 != 5).map(|&(at, _)| at).collect();
            receiver.receive_all(&clean_line(&sent.stream), &starts);
            receiver.picture().patch = i > 0;
            *got = receiver.picture().image().and_then(|got| image.psnr(&got)).unwrap_or(0.0);
        }
        // Neighbours predict a plain ramp perfectly, which a rounded spare can't.
        better &= got[0] < got[1].min(got[2]) && (name == "ramp" || got[1] < got[2]);
        list.push(format!("{name} {:.1}, {:.1}, {:.1} dB", got[0], got[1], got[2]));
    }
    ensure(better, &format!("lost tiles drawn gray, from their neighbours, and from spares: {}", list.join("; ")))
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Result<Self, String> {
        let dir = std::env::temp_dir().join(format!("haar-modem-{tag}-{}", std::process::id()));
        fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Self(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn append(job: &Job<'_>, data: &[u8]) -> Result<(), Failure> {
    let mut file = if job.resume { fs::read(job.part).unwrap_or_default() } else { Vec::new() };
    file.extend_from_slice(data);
    fs::write(job.part, file).map_err(|e| Failure::Other(e.to_string()))
}

const fn local(bytes: u64, sha256: &'static str) -> Item {
    Item { set: "local", name: "file.bin", url: "https://example.invalid/", bytes, sha256 }
}

fn check_fetch() -> Result<(), String> {
    println!("fetch, with simulated faults and no network");
    let temp = TempDir::new("check")?;
    let mut r = Rng::new(7, 0);
    let good: Vec<u8> = (0..5_000).map(|_| r.next().to_le_bytes()[0]).collect();
    let sha: &'static str = Box::leak(hex(&good).into_boxed_str());
    let item = local(good.len() as u64, sha);
    let done = temp.0.join(item.name);
    let (mut finished, mut caught) = (0, 0);
    for _ in 0..500 {
        let _ = fs::remove_file(&done);
        for _attempt in 0..100 {
            let result = fetch::fetch_one(&item, &temp.0, &mut |job| {
                let at = if job.resume { fs::metadata(job.part).map_or(0, |m| m.len()) } else { 0 };
                let at = usize::try_from(at).unwrap_or(0);
                let mut rest = good[at..].to_vec();
                match r.below(6) {
                    0 => {
                        append(job, &rest[..r.below(rest.len() + 1)])?;
                        let why = "simulated".into();
                        Err(if r.below(2) == 0 { Failure::Cut(why) } else { Failure::Other(why) })
                    }
                    1 => append(job, &rest[..r.below(rest.len() + 1)]),
                    2 => {
                        let at = r.below(rest.len().max(1));
                        if let Some(b) = rest.get_mut(at) {
                            *b ^= 1 << r.below(8);
                        }
                        append(job, &rest)
                    }
                    3 => Err(Failure::RangeRefused),
                    4 => {
                        rest.push(0);
                        append(job, &rest)
                    }
                    _ => append(job, &rest),
                }
            });
            if result.is_ok() {
                break;
            }
            caught += 1;
            if done.exists() {
                return ensure(false, "a failed download never gets the real name");
            }
        }
        if fs::read(&done).ok().as_ref() == Some(&good) {
            finished += 1;
        }
    }
    ensure(finished == 500, &format!("500 files arrived intact, {caught} failed runs caught on the way"))
}

struct Site<'a> {
    file: &'a [u8],
    stop: AtomicBool,
    requests: AtomicUsize,
}

impl Site<'_> {
    fn answer(&self, mut stream: &TcpStream) -> std::io::Result<()> {
        let (mut path, mut from) = (String::new(), None);
        for line in BufReader::new(stream).lines() {
            let line = line?.to_ascii_lowercase();
            if line.is_empty() {
                break;
            }
            if let Some(rest) = line.strip_prefix("get /") {
                rest.split([' ', '/']).next().unwrap_or("").clone_into(&mut path);
            }
            if let Some(range) = line.strip_prefix("range: bytes=") {
                from = range.trim_end_matches('-').parse::<usize>().ok();
            }
        }
        self.requests.fetch_add(1, Ordering::Relaxed);
        let size = self.file.len();
        if path == "empty" {
            return Ok(());
        }
        if path == "missing" {
            return stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
        if path == "endless" {
            stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")?;
            let zeros = vec![0; 1 << 16];
            for _ in 0..64 {
                stream.write_all(&zeros)?;
            }
            return Ok(());
        }
        let at = from.filter(|&at| path != "no-range" && at < size);
        let body = &self.file[at.unwrap_or(0)..];
        let head = at.map_or_else(
            || "HTTP/1.1 200 OK".to_owned(),
            |at| format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {at}-{}/{size}", size - 1),
        );
        write!(stream, "{head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
        let send = if path == "cut" { body.len() / 2 + 1 } else { body.len() };
        stream.write_all(&body[..send])?;
        stream.flush()
    }

    fn open<R>(&self, work: impl FnOnce(SocketAddr) -> R) -> Result<R, String> {
        let door = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let address = door.local_addr().map_err(|e| e.to_string())?;
        Ok(std::thread::scope(|s| {
            s.spawn(|| {
                for stream in door.incoming().flatten() {
                    if self.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    s.spawn(move || {
                        let _ = self.answer(&stream);
                    });
                }
            });
            let result = work(address);
            self.stop.store(true, Ordering::Relaxed);
            let _ = TcpStream::connect(address);
            result
        }))
    }
}

fn local_curl(job: &Job<'_>) -> Result<(), Failure> {
    let mut command = fetch::curl_command(job);
    command.args(["--proto", "=http"]);
    command.stderr(std::process::Stdio::null());
    fetch::run_curl(command)
}

fn remote(address: SocketAddr, page: &str, item: Item) -> Item {
    let url = Box::leak(format!("http://{address}/{page}/{}", item.name).into_boxed_str());
    Item { url, ..item }
}

fn check_curl() -> Result<(), String> {
    println!("fetch, with the real curl against a local server");
    let temp = TempDir::new("curl")?;
    let mut good = vec![0; 300_000];
    random_bytes(&mut Rng::new(8, 0), &mut good);
    let sha: &'static str = Box::leak(hex(&good).into_boxed_str());
    let server = Site { file: &good, stop: AtomicBool::new(false), requests: AtomicUsize::new(0) };
    let (done, part) = (temp.0.join("file.bin"), temp.0.join("file.bin.part"));
    let size = |path: &Path| fs::metadata(path).map_or(0, |m| m.len());
    server.open(|address| {
        // What was left of an earlier try, the page, whether it should work, and after how many requests.
        for (left, page, works, tries, what) in [
            (Some(0), "good", true, 1, "plain download"),
            (Some(0), "cut", false, 6, "a line that keeps dropping still makes progress"),
            (None, "good", true, 1, "and the next run finishes it"),
            (Some(1_000), "no-range", true, 2, "a server that cannot resume gets a fresh start"),
            (Some(0), "missing", false, 1, "a missing file fails at once"),
            (Some(0), "empty", false, 6, "a server that hangs up without a word is retried"),
            (Some(0), "endless", false, 1, "an endless file is stopped"),
        ] {
            let _ = fs::remove_file(&done);
            if let Some(left) = left {
                fs::write(&part, &good[..left]).map_err(|e| e.to_string())?;
            }
            let before = server.requests.load(Ordering::Relaxed);
            let result = fetch::fetch_one(&remote(address, page, local(300_000, sha)), &temp.0, &mut |j| local_curl(j));
            let asked = server.requests.load(Ordering::Relaxed) - before;
            let kept = page != "cut" || size(&part) > 290_000 && fs::read(&part).is_ok_and(|part| good.starts_with(&part));
            let fine = matches!(result, Ok(Outcome::Verified)) == works && kept && size(&part) <= 600_000;
            ensure(fine && (asked == tries || page == "endless"), &format!("{what} ({asked} requests)"))?;
        }
        Ok(())
    })?
}

type Case<'a> = (&'a str, Box<dyn FnMut() + 'a>);

fn compare(title: &str, units: f64, mut cases: Vec<Case<'_>>) {
    const ROUNDS: usize = 41;
    let mut loops = vec![1u32; cases.len()];
    for (case, loops) in cases.iter_mut().zip(&mut loops) {
        loop {
            let start = Instant::now();
            (0..*loops).for_each(|_| case.1());
            if start.elapsed().as_micros() > 1_000 {
                break;
            }
            *loops *= 2;
        }
    }
    let mut times = vec![Vec::with_capacity(ROUNDS); cases.len()];
    for round in 0..ROUNDS {
        for i in 0..cases.len() {
            let i = if round % 2 == 0 { i } else { cases.len() - 1 - i };
            let start = Instant::now();
            (0..loops[i]).for_each(|_| cases[i].1());
            times[i].push(start.elapsed().as_secs_f64() * 1e9 / f64::from(loops[i]));
        }
    }
    println!("\n{title}");
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    for (case, t) in cases.iter().zip(&times) {
        let ratio = median(times[0].iter().zip(t).map(|(a, b)| a / b).collect());
        let ns = median(t.clone());
        println!("  {:<28} {ratio:>6.2}x {ns:>13.1} ns {:>10.1} M/s", case.0, units * 1e3 / ns);
    }
}

fn bench() -> Result<(), String> {
    let (mut wide, mut plain) = (Noise::new(1, 1), Noise::portable(1, 1));
    println!("AVX-512 noise: {}", if wide.is_wide() { "yes" } else { "no, falling back" });
    let (mut a, mut b) = (vec![0f32; 8192], vec![0f32; 8192]);
    compare("noise, 8192 samples (M/s = million samples)", 8192.0, vec![
        ("ours, baseline x86-64", Box::new(|| plain.fill(black_box(&mut a)))),
        ("ours, AVX-512", Box::new(|| wide.fill(black_box(&mut b)))),
    ]);

    bench_modem();
    bench_codec()?;
    bench_coding()
}

#[expect(clippy::cast_precision_loss, reason = "display only")]
fn bench_codec() -> Result<(), String> {
    for name in ["clouds", "white"] {
        let image = find_image(name)?;
        let units = image.pixels().len() as f64;
        let [mut plain, mut fast] = [Sender::portable(&image).ok_or("bad image")?, Sender::new(&image).ok_or("bad image")?];
        let pack = |sender: &mut Sender| GROUPS.map(|(layer, each)| compress(sender, layer, each, 6));
        let ready = pack(&mut plain);
        ensure(ready == pack(&mut fast), "both paths make the same packets")?;
        let mut receiver = Picture::blank(image.width(), image.height()).ok_or("bad image")?;
        let mut unpack = || {
            for ((layer, _), packets) in GROUPS.into_iter().zip(&ready) {
                for (tiles, bytes) in packets {
                    let _ = receiver.unpack(&Packet { layer, step: 6, tiles }, black_box(bytes));
                }
            }
        };
        unpack();
        compare(&format!("codec, {name} 256x256 (M/s = million pixels)"), units, vec![
            ("pack, portable", Box::new(|| drop(black_box(pack(&mut plain))))),
            ("pack, AVX-512", Box::new(|| drop(black_box(pack(&mut fast))))),
            ("unpack", Box::new(unpack)),
            ("transform", Box::new(|| drop(black_box(Sender::new(black_box(&image)))))),
        ]);
        let picture = fast.picture();
        compare("  rebuild", units, vec![("picture", Box::new(|| drop(black_box(picture.image()))))]);
    }
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "display only")]
fn bench_modem() {
    let bytes = [0x5Au8; BLOCK_BITS / 8];
    let (mut signal, mut got) = ([0.0; BLOCK_BITS], [0u8; BLOCK_BITS / 8]);
    let mut received = [0.0; BLOCK_BITS];
    modulate(&bytes, &mut received);
    compare("modem, 2048 bits (M/s = Mbit/s)", BLOCK_BITS as f64, vec![
        ("modulate", Box::new(|| modulate(black_box(&bytes), black_box(&mut signal)))),
        ("demodulate", Box::new(|| demodulate(black_box(&received), black_box(&mut got)))),
    ]);
    {
        let symbols = BLOCK_BITS / 2;
        let (bytes, floats) = (&bytes[..symbols / 4], 2 * symbols);
        let (mut slow, mut quick) = (Shaper::portable(), Shaper::new());
        let mut samples = vec![0.0; SAMPLES * floats];
        let mut other = samples.clone();
        compare(&format!("transmit filter, {symbols} symbols (M/s = million samples)"), (SAMPLES * symbols) as f64, vec![
            ("portable", Box::new(|| slow.shape(black_box(bytes), black_box(&mut samples)))),
            ("AVX2", Box::new(|| quick.shape(black_box(bytes), black_box(&mut other)))),
        ]);
        let (mut slow, mut quick) = (Matched::portable(), Matched::new());
        let mut out = vec![0.0; floats];
        let mut other = out.clone();
        compare(&format!("receive filter, {symbols} symbols (M/s = million samples)"), (SAMPLES * symbols) as f64, vec![
            ("portable", Box::new(|| slow.receive(black_box(&samples), black_box(&mut out)))),
            ("AVX2", Box::new(|| quick.receive(black_box(&samples), black_box(&mut other)))),
        ]);
    }
}

fn bench_coding() -> Result<(), String> {
    let (mut r, mut data) = (Rng::new(25, 0), [0; 100]);
    random_bytes(&mut r, &mut data);
    for rate in [Rate::Half, Rate::FiveSixths] {
        let mut sent = Stream::default();
        encode(&data, rate, &mut sent);
        let line = &clean_line(&sent)[..sent.len()];
        compare(&format!("{rate:?} encoder, 100 bytes (M/s = Mbit/s)"), 800.0, vec![
            ("64 bits at once", Box::new(|| encode(black_box(&data), rate, &mut black_box(Stream::default())))),
        ]);
        let decode = |mut decoder: Decoder| {
            let mut soft = vec![0; line.len()];
            move || {
                for _ in 0..LANES {
                    soften(black_box(line), rate, &mut soft);
                    decoder.load(&soft, rate, 100);
                }
                decoder.run();
                black_box(decoder.read(0));
            }
        };
        compare(&format!("{rate:?} decoder, 8 x 100 bytes (M/s = Mbit/s)"), 6_400.0, vec![
            ("portable", Box::new(decode(Decoder::portable()))),
            ("AVX-512", Box::new(decode(Decoder::default()))),
        ]);
    }
    let image = find_image("clouds")?;
    let sent = packet::send(&image, 0, &PLAN).ok_or("the picture was refused")?;
    let (line, starts) = (clean_line(&sent.stream), sent.starts());
    let mut recording = vec![0.0; 4 * line.len() + 1_000];
    add_burst(&mut recording, (&sent.stream, 0, line.len() / 2), Burst { at: 50.3, phase: 0.2, strength: 1.0 });
    hiss(&mut recording, 6.0, 1);
    let mut receiver = Receiver::new(256, 256, 0).ok_or("bad image")?;
    let samples = f64::from(u32::try_from(recording.len()).unwrap_or(0)) / 2.0;
    compare("whole receiver, clouds 256x256 (M/s = million samples)", samples, vec![("samples to picture", Box::new(|| {
        let _ = listen(&mut receiver, black_box(&recording));
        drop(black_box(receiver.picture().image()));
    }))]);
    compare("packets, clouds 256x256 (M/s = million symbols)", f64::from(u32::try_from(line.len()).unwrap_or(0)) / 2.0, vec![
        ("send", Box::new(|| drop(black_box(packet::send(black_box(&image), 0, &PLAN))))),
        ("receive", Box::new(|| drop(black_box(receiver.receive_all(black_box(&line), &starts))))),
    ]);
    Ok(())
}
