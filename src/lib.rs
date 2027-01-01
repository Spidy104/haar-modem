pub mod rng {
    #![expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "random words are split and reinterpreted on purpose"
    )]

    const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
    pub const LANES: usize = 8;
    pub const BLOCK: usize = 16;

    #[must_use]
    pub const fn mix(z: u64) -> u64 {
        let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    const fn splitmix(state: &mut u64) -> u64 {
        *state = state.wrapping_add(GOLDEN);
        mix(*state)
    }

    #[derive(Clone, Debug)]
    pub struct Rng([u64; 4]);

    impl Rng {
        #[must_use]
        pub fn new(seed: u64, stream: u64) -> Self {
            let mut s = mix(seed.wrapping_add(GOLDEN)) ^ mix(stream).rotate_left(32);
            Self(core::array::from_fn(|_| splitmix(&mut s)))
        }

        #[must_use]
        pub const fn from_state(state: [u64; 4]) -> Self {
            Self(state)
        }

        pub const fn next(&mut self) -> u64 {
            let s = &mut self.0;
            let out = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
            let t = s[1] << 17;
            s[2] ^= s[0];
            s[3] ^= s[1];
            s[1] ^= s[2];
            s[0] ^= s[3];
            s[2] ^= t;
            s[3] = s[3].rotate_left(45);
            out
        }

        pub fn below(&mut self, n: usize) -> usize {
            ((u128::from(self.next()) * n as u128) >> 64) as usize
        }
    }

    type State = [[u64; LANES]; 4];

    const GAUSS: [[u32; 32]; 6] = [
        [
            0x40C1_C958, 0x40BE_2F41, 0x40BA_8444, 0x40B6_C76F, 0x40B2_F7B7, 0x40AF_13F7, 0x40AB_1AEB, 0x40A7_0B2D,
            0x40A2_E32F, 0x409E_A130, 0x409A_433C, 0x4095_C71A, 0x4091_2A44, 0x408C_69D6, 0x4087_827A, 0x4082_704C,
            0x407A_5D77, 0x406F_70B6, 0x4064_0D44, 0x4058_2331, 0x404B_9EB5, 0x403E_66C6, 0x4030_5AF3, 0x4021_4FF2,
            0x4011_09E6, 0x3FFE_641F, 0x3FD6_8548, 0x3FA8_B4AD, 0x3F63_1C3E, 0x3EA3_2520, 0x0000_0000, 0x40C5_5367,
        ],
        [
            0xBDDB_C1A4, 0xBDDF_B64E, 0xBDE3_E2C9, 0xBDE8_4C5C, 0xBDEC_F906, 0xBDF1_EF9E, 0xBDF7_3801, 0xBDFC_DB3F,
            0xBE01_71F1, 0xBE04_AF1B, 0xBE08_2C5F, 0xBE0B_F253, 0xBE10_0B42, 0xBE14_8398, 0xBE19_6A81, 0xBE1E_D2BB,
            0xBE24_D3BB, 0xBE2B_8B50, 0xBE33_2002, 0xBE3B_C49E, 0xBE45_BDB1, 0xBE51_6A45, 0xBE5F_5285, 0xBE70_417B,
            0xBE82_BAC0, 0xBE90_817F, 0xBEA3_5A99, 0xBEBF_3007, 0xBEED_C751, 0xBF28_C76C, 0x0000_0000, 0xBDD8_0023,
        ],
        [
            0x3D0E_6F35, 0x3D10_DD78, 0x3D13_6C1B, 0x3D16_1DFF, 0x3D18_F660, 0x3D1B_F8E7, 0x3D1F_29C1, 0x3D22_8DAF,
            0x3D26_2A29, 0x3D2A_057B, 0x3D2E_26FA, 0x3D32_9730, 0x3D37_602D, 0x3D3C_8DD7, 0x3D42_2E66, 0x3D48_52F5,
            0x3D4F_104E, 0x3D56_7FEE, 0x3D5E_C16E, 0x3D67_FC65, 0x3D72_62F2, 0x3D7E_3526, 0x3D85_E2B1, 0x3D8D_BE92,
            0x3D96_EFA3, 0x3DA1_BD70, 0x3DAE_4B84, 0x3DBB_C374, 0x3DC3_77F8, 0x3D8D_58E7, 0x0000_0000, 0x3D0C_1EC4,
        ],
        [
            0xBC79_FBD6, 0xBC7E_2570, 0xBC81_428A, 0xBC83_8FB9, 0xBC85_FCE2, 0xBC88_8CFC, 0xBC8B_4361, 0xBC8E_23E1,
            0xBC91_32DA, 0xBC94_754C, 0xBC97_F103, 0xBC9B_ACB9, 0xBC9F_B049, 0xBCA4_04F5, 0xBCA8_B5B7, 0xBCAD_CFAD,
            0xBCB3_62A5, 0xBCB9_81D7, 0xBCC0_44E1, 0xBCC7_C912, 0xBCD0_3330, 0xBCD9_B1E8, 0xBCE4_811A, 0xBCF0_EE56,
            0xBCFF_5EC6, 0xBD08_2B7C, 0xBD12_4470, 0xBD1E_8E7A, 0xBD2F_7D3D, 0xBD6A_C75E, 0x0000_0000, 0xBC76_041E,
        ],
        [
            0x3C0B_8291, 0x3C0D_CA6D, 0x3C10_2F58, 0x3C12_B3C9, 0x3C15_5A83, 0x3C18_26A1, 0x3C1B_1BA6, 0x3C1E_3D8E,
            0x3C21_90E4, 0x3C25_1ADC, 0x3C28_E173, 0x3C2C_EB9A, 0x3C31_4165, 0x3C35_EC4B, 0x3C3A_F77B, 0x3C40_703F,
            0x3C46_6688, 0x3C4C_ED9C, 0x3C54_1D02, 0x3C5C_11BC, 0x3C64_EFF4, 0x3C6E_E53D, 0x3C7A_2BAA, 0x3C83_870A,
            0x3C8A_F6DF, 0x3C93_A4D3, 0x3C9D_E33C, 0x3CAA_162C, 0x3CB8_3A49, 0x3CB0_3668, 0x0000_0000, 0x3C09_5591,
        ],
        [
            0xBB95_3180, 0xBB97_9AD9, 0xBB9A_2291, 0xBB9C_CB33, 0xBB9F_9799, 0xBBA2_8AF5, 0xBBA5_A8E4, 0xBBA8_F57E,
            0xBBAC_7569, 0xBBB0_2DF9, 0xBBB4_254D, 0xBBB8_6273, 0xBBBC_EDA4, 0xBBC1_D079, 0xBBC7_1640, 0xBBCC_CC5F,
            0xBBD3_02DC, 0xBBD9_CD04, 0xBBE1_4252, 0xBBE9_7F9B, 0xBBF2_A8AB, 0xBBFC_EA69, 0xBC04_3EEA, 0xBC0A_D608,
            0xBC12_69F5, 0xBC1B_3892, 0xBC25_92AF, 0xBC31_E12C, 0xBC40_C74C, 0xBC62_BA3A, 0x0000_0000, 0xBB92_E440,
        ],
    ];

    #[must_use]
    #[expect(clippy::suboptimal_flops, reason = "fused steps would change results between CPUs")]
    pub fn normal(word: u32) -> f32 {
        let bits = ((word & 0x7FFF_FFFF | 1) as f32).to_bits();
        let slot = (bits >> 23) as usize % 32;
        let x = f32::from_bits(bits & 0x7F_FFFF | 0x3F80_0000) - 1.5;
        let mut poly = 0.0;
        for row in GAUSS.iter().rev() {
            poly = poly * x + f32::from_bits(row[slot]);
        }
        f32::from_bits(poly.to_bits() ^ word & 0x8000_0000)
    }

    fn blocks(s: &mut State, out: &mut [[f32; BLOCK]]) {
        for o in out {
            for lane in 0..LANES {
                let w = s[0][lane].wrapping_add(s[3][lane]).rotate_left(23).wrapping_add(s[0][lane]);
                let t = s[1][lane] << 17;
                s[2][lane] ^= s[0][lane];
                s[3][lane] ^= s[1][lane];
                s[1][lane] ^= s[2][lane];
                s[0][lane] ^= s[3][lane];
                s[2][lane] ^= t;
                s[3][lane] = s[3][lane].rotate_left(45);
                o[2 * lane] = normal(w as u32);
                o[2 * lane + 1] = normal((w >> 32) as u32);
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f,avx512dq")]
    fn blocks_wide(state: &mut State, out: &mut [[f32; BLOCK]]) {
        use core::arch::x86_64::{
            _mm512_add_epi64, _mm512_add_ps, _mm512_and_si512, _mm512_andnot_si512, _mm512_castps_si512,
            _mm512_castsi512_ps, _mm512_cvtepi32_ps, _mm512_loadu_ps, _mm512_loadu_si512, _mm512_mul_ps,
            _mm512_or_si512, _mm512_permutex2var_ps, _mm512_rol_epi64, _mm512_set1_epi32, _mm512_set1_ps,
            _mm512_setzero_ps, _mm512_slli_epi64, _mm512_srli_epi32, _mm512_storeu_ps, _mm512_storeu_si512,
            _mm512_sub_ps, _mm512_xor_si512,
        };
        // SAFETY: each row of the state is 64 readable bytes and loadu needs no alignment.
        let mut s = state.each_ref().map(|row| unsafe { _mm512_loadu_si512(row.as_ptr().cast()) });
        let table = GAUSS.each_ref().map(|row| {
            let (low, high) = row.split_at(16);
            // SAFETY: each half row is 16 readable u32, the same size as 16 f32.
            unsafe { (_mm512_loadu_ps(low.as_ptr().cast()), _mm512_loadu_ps(high.as_ptr().cast())) }
        });
        let sign = _mm512_set1_epi32(i32::MIN);
        for o in out {
            let w = _mm512_add_epi64(_mm512_rol_epi64::<23>(_mm512_add_epi64(s[0], s[3])), s[0]);
            let t = _mm512_slli_epi64::<17>(s[1]);
            s[2] = _mm512_xor_si512(s[2], s[0]);
            s[3] = _mm512_xor_si512(s[3], s[1]);
            s[1] = _mm512_xor_si512(s[1], s[2]);
            s[0] = _mm512_xor_si512(s[0], s[3]);
            s[2] = _mm512_xor_si512(s[2], t);
            s[3] = _mm512_rol_epi64::<45>(s[3]);
            let size = _mm512_or_si512(_mm512_andnot_si512(sign, w), _mm512_set1_epi32(1));
            let bits = _mm512_castps_si512(_mm512_cvtepi32_ps(size));
            let slot = _mm512_srli_epi32::<23>(bits);
            let fraction = _mm512_and_si512(bits, _mm512_set1_epi32(0x7F_FFFF));
            let x = _mm512_castsi512_ps(_mm512_or_si512(fraction, _mm512_set1_epi32(0x3F80_0000)));
            let x = _mm512_sub_ps(x, _mm512_set1_ps(1.5));
            let mut poly = _mm512_setzero_ps();
            for &(low, high) in table.iter().rev() {
                poly = _mm512_add_ps(_mm512_mul_ps(poly, x), _mm512_permutex2var_ps(low, slot, high));
            }
            let value = _mm512_xor_si512(_mm512_castps_si512(poly), _mm512_and_si512(sign, w));
            // SAFETY: `o` is 16 writable f32 and storeu needs no alignment.
            unsafe { _mm512_storeu_ps(o.as_mut_ptr(), _mm512_castsi512_ps(value)) };
        }
        for (row, s) in state.iter_mut().zip(s) {
            // SAFETY: each row of the state is 64 writable bytes and storeu needs no alignment.
            unsafe { _mm512_storeu_si512(row.as_mut_ptr().cast(), s) };
        }
    }

    #[derive(Clone, Debug)]
    pub struct Noise {
        state: State,
        wide: bool,
    }

    impl Noise {
        #[must_use]
        pub fn portable(seed: u64, stream: u64) -> Self {
            let mut r = Rng::new(seed, stream);
            Self { state: core::array::from_fn(|_| core::array::from_fn(|_| r.next())), wide: false }
        }

        #[must_use]
        pub fn new(seed: u64, stream: u64) -> Self {
            #[cfg(target_arch = "x86_64")]
            let wide = is_x86_feature_detected!("avx512f")
                && is_x86_feature_detected!("avx512dq");
            #[cfg(not(target_arch = "x86_64"))]
            let wide = false;
            Self { wide, ..Self::portable(seed, stream) }
        }

        #[must_use]
        pub const fn is_wide(&self) -> bool {
            self.wide
        }

        pub fn fill(&mut self, out: &mut [f32]) {
            let (whole, rest) = out.as_chunks_mut::<BLOCK>();
            self.run(whole);
            if !rest.is_empty() {
                let mut last = [[0.0; BLOCK]];
                self.run(&mut last);
                rest.copy_from_slice(&last[0][..rest.len()]);
            }
        }

        fn run(&mut self, out: &mut [[f32; BLOCK]]) {
            #[cfg(target_arch = "x86_64")]
            if self.wide {
                // SAFETY: `wide` is private and only `new` sets it, after detecting both features.
                unsafe { blocks_wide(&mut self.state, out) };
                return;
            }
            blocks(&mut self.state, out);
        }
    }
}

pub mod image {
    use crate::flate::{MAX_RATIO, adler32, crc32, inflate};
    use crate::rng::{Rng, mix};

    pub const MAX_PIXELS: usize = 1 << 26;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Image {
        width: usize,
        height: usize,
        pixels: Vec<u8>,
    }

    impl Image {
        #[must_use]
        pub fn new(width: usize, height: usize, pixels: Vec<u8>) -> Option<Self> {
            let count = width.checked_mul(height)?;
            (count > 0 && count <= MAX_PIXELS && pixels.len() == count).then_some(Self { width, height, pixels })
        }

        #[must_use]
        pub const fn width(&self) -> usize {
            self.width
        }

        #[must_use]
        pub const fn height(&self) -> usize {
            self.height
        }

        #[must_use]
        pub fn pixels(&self) -> &[u8] {
            &self.pixels
        }

        #[must_use]
        pub fn to_pgm(&self) -> Vec<u8> {
            let mut out = format!("P5\n{} {}\n255\n", self.width, self.height).into_bytes();
            out.extend_from_slice(&self.pixels);
            out
        }

        #[must_use]
        pub fn from_pgm(bytes: &[u8]) -> Option<Self> {
            let mut rest = bytes.strip_prefix(b"P5")?;
            let mut field = || {
                let start = rest.len();
                loop {
                    match rest.first()? {
                        b'#' => rest = &rest[rest.iter().position(|&b| b == b'\n')?..],
                        b if b.is_ascii_whitespace() => rest = &rest[1..],
                        _ => break,
                    }
                }
                if rest.len() == start {
                    return None;
                }
                let digits = rest.iter().position(|b| !b.is_ascii_digit())?;
                let (number, tail) = rest.split_at(digits);
                rest = tail;
                core::str::from_utf8(number).ok()?.parse::<usize>().ok()
            };
            let (width, height, max) = (field()?, field()?, field()?);
            let (space, pixels) = rest.split_first()?;
            if max != 255 || !space.is_ascii_whitespace() || width.checked_mul(height)? != pixels.len() {
                return None;
            }
            Self::new(width, height, pixels.to_vec())
        }

        #[must_use]
        pub fn open(bytes: &[u8]) -> Option<Self> {
            match bytes.first_chunk::<4>()? {
                [b'P', b'5', ..] => Self::from_pgm(bytes),
                [b'M', b'M', 0, 42] => Self::from_tiff(bytes),
                [0x89, b'P', b'N', b'G'] => Self::from_png(bytes),
                _ => None,
            }
        }

        #[must_use]
        pub fn from_tiff(bytes: &[u8]) -> Option<Self> {
            let short = |at: usize| Some(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
            let long = |at: usize| usize::try_from(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?)).ok();
            if !bytes.starts_with(b"MM\0*") {
                return None;
            }
            let table = long(4)?;
            let (mut width, mut height, mut start, mut size) = (None, None, None, None);
            for i in 0..usize::from(short(table)?) {
                let at = table + 2 + 12 * i;
                let value = match short(at + 2)? {
                    3 => usize::from(short(at + 8)?),
                    4 => long(at + 8)?,
                    _ => continue,
                };
                let single = long(at + 4)? == 1;
                match short(at)? {
                    256 => width = Some(value),
                    257 => height = Some(value),
                    273 if single => start = Some(value),
                    279 if single => size = Some(value),
                    258 if value != 8 => return None,
                    259 | 262 | 277 if value != 1 => return None,
                    273 | 279 => return None,
                    _ => {}
                }
            }
            let (start, size) = (start?, size?);
            Self::new(width?, height?, bytes.get(start..start.checked_add(size)?)?.to_vec())
        }

        #[must_use]
        pub fn from_png(bytes: &[u8]) -> Option<Self> {
            let mut rest = bytes.strip_prefix(b"\x89PNG\r\n\x1A\n")?;
            let mut chunk = || {
                let size = usize::try_from(u32::from_be_bytes(*rest.first_chunk()?)).ok()?;
                let covered = rest.get(4..)?.get(..size.checked_add(4)?)?;
                let sum = rest.get(8 + size..)?.first_chunk()?;
                rest = &rest[12 + size..];
                (crc32(covered) == u32::from_be_bytes(*sum)).then(|| covered.split_first_chunk::<4>())?
            };
            let (b"IHDR", header) = chunk()? else { return None };
            let (width, header) = header.split_first_chunk()?;
            let (height, kind) = header.split_first_chunk()?;
            let channels = match kind {
                b"\x08\0\0\0\0" => 1,
                b"\x08\x02\0\0\0" => 3,
                _ => return None,
            };
            let number = |bytes: &[u8; 4]| usize::try_from(u32::from_be_bytes(*bytes)).ok();
            let (width, height) = (number(width)?, number(height)?);
            let count = width.checked_mul(height).filter(|&n| n > 0 && n <= MAX_PIXELS)?;
            let mut packed = Vec::with_capacity(bytes.len());
            loop {
                match chunk()? {
                    (b"IDAT", data) => packed.extend_from_slice(data),
                    (b"IEND", _) => break,
                    (kind, _) if kind[0].is_ascii_uppercase() && kind != b"PLTE" => return None,
                    _ => {}
                }
            }
            let (&[method, flags], packed) = packed.split_first_chunk()?;
            let (packed, sum) = packed.split_last_chunk()?;
            let size = channels * count + height;
            let header_ok = method & 15 == 8 && flags & 32 == 0 && u16::from_be_bytes([method, flags]) % 31 == 0;
            if !header_ok || size / MAX_RATIO > packed.len() {
                return None;
            }
            let mut raw = vec![0; size];
            if inflate(packed, &mut raw)? != packed.len() || adler32(&raw) != u32::from_be_bytes(*sum) {
                return None;
            }
            let stride = channels * width;
            let mut above = vec![0; stride];
            let mut pixels = Vec::with_capacity(count);
            for row in raw.chunks_exact_mut(stride + 1) {
                let (filter, row) = row.split_first_mut()?;
                if channels == 1 {
                    unfilter::<1>(*filter, &above, row)?;
                    pixels.extend_from_slice(row);
                } else {
                    unfilter::<3>(*filter, &above, row)?;
                    pixels.extend(row.as_chunks().0.iter().map(|&rgb| gray(rgb)));
                }
                above.copy_from_slice(row);
            }
            Self::new(width, height, pixels)
        }

        /// Stored without compression, so it opens anywhere and needs no encoder.
        #[must_use]
        pub fn to_png(&self) -> Vec<u8> {
            let word = |n: usize| u32::try_from(n).unwrap_or(u32::MAX).to_be_bytes();
            let raw: Vec<u8> = self.pixels.chunks(self.width).flat_map(|row| core::iter::once(&0).chain(row)).copied().collect();
            let mut packed = vec![0x78, 0x01];
            let blocks = raw.len().div_ceil(65_535);
            for (i, block) in (1..).zip(raw.chunks(65_535)) {
                let size = u16::try_from(block.len()).unwrap_or(u16::MAX);
                packed.push(u8::from(i == blocks));
                packed.extend([size, !size].into_iter().flat_map(u16::to_le_bytes));
                packed.extend_from_slice(block);
            }
            packed.extend(adler32(&raw).to_be_bytes());
            let header = [&word(self.width)[..], &word(self.height), b"\x08\0\0\0\0"].concat();
            let mut out = b"\x89PNG\r\n\x1A\n".to_vec();
            for (kind, data) in [(b"IHDR", header), (b"IDAT", packed), (b"IEND", Vec::new())] {
                out.extend(word(data.len()));
                let start = out.len();
                out.extend_from_slice(kind);
                out.extend(data);
                out.extend(crc32(&out[start..]).to_be_bytes());
            }
            out
        }

        #[must_use]
        pub fn shrink(&self, by: usize) -> Option<Self> {
            let (width, height) = (self.width.checked_div(by)?, self.height / by);
            let mean = |i: usize| {
                let (left, top) = (i % width * by, i / width * by);
                let rows = (top..top + by).flat_map(|y| &self.pixels[y * self.width + left..][..by]);
                let sum = rows.map(|&p| usize::from(p)).sum::<usize>();
                u8::try_from((sum + by * by / 2) / (by * by)).unwrap_or(u8::MAX)
            };
            Self::new(width, height, (0..width * height).map(mean).collect())
        }

        /// `None` if the shapes differ.
        #[must_use]
        #[expect(clippy::cast_precision_loss, reason = "sums stay below 2^53")]
        pub fn mean_square(&self, other: &Self) -> Option<f64> {
            let same_shape = self.width == other.width && self.height == other.height;
            let square = |(&a, &b): (&u8, &u8)| u64::from(a.abs_diff(b)).pow(2);
            let sum: u64 = self.pixels.iter().zip(&other.pixels).map(square).sum();
            same_shape.then_some(sum as f64 / self.pixels.len() as f64)
        }

        #[must_use]
        pub fn psnr(&self, other: &Self) -> Option<f64> {
            self.mean_square(other).map(|error| 10.0 * (65_025.0 / error).log10())
        }
    }

    const fn gray([r, g, b]: [u8; 3]) -> u8 {
        (19_595 * r as u32 + 38_470 * g as u32 + 7_471 * b as u32 + 32_768).to_le_bytes()[2]
    }

    fn paeth(left: u8, up: u8, corner: u8) -> u8 {
        let (a, b, c) = (i16::from(left), i16::from(up), i16::from(corner));
        let (to_left, to_up, to_corner) = ((b - c).abs(), (a - c).abs(), (a + b - 2 * c).abs());
        if to_left <= to_up && to_left <= to_corner {
            left
        } else if to_up <= to_corner {
            up
        } else {
            corner
        }
    }

    fn unfilter<const N: usize>(filter: u8, above: &[u8], row: &mut [u8]) -> Option<()> {
        let (mut left, mut corner) = ([0u8; N], [0u8; N]);
        let pixels = above.as_chunks::<N>().0.iter().zip(row.as_chunks_mut::<N>().0);
        match filter {
            0 => {}
            1 => pixels.for_each(|(_, x)| {
                left = core::array::from_fn(|i| x[i].wrapping_add(left[i]));
                *x = left;
            }),
            2 => row.iter_mut().zip(above).for_each(|(x, up)| *x = x.wrapping_add(*up)),
            3 => pixels.for_each(|(up, x)| {
                left = core::array::from_fn(|i| x[i].wrapping_add(left[i].midpoint(up[i])));
                *x = left;
            }),
            4 => pixels.for_each(|(up, x)| {
                left = core::array::from_fn(|i| x[i].wrapping_add(paeth(left[i], up[i], corner[i])));
                (corner, *x) = (*up, left);
            }),
            _ => return None,
        }
        Some(())
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Pattern {
        Flat,
        Ramp,
        Checker,
        Impulse,
        TileEdges,
        Bars,
        White,
        Clouds,
    }

    pub const PATTERNS: [(&str, Pattern); 8] = [
        ("flat", Pattern::Flat),
        ("ramp", Pattern::Ramp),
        ("checker", Pattern::Checker),
        ("impulse", Pattern::Impulse),
        ("tile-edges", Pattern::TileEdges),
        ("bars", Pattern::Bars),
        ("white", Pattern::White),
        ("clouds", Pattern::Clouds),
    ];

    const fn cell(x: usize, y: usize, salt: u64) -> u64 {
        mix(mix(x as u64 ^ (salt << 48)).wrapping_add(y as u64))
    }

    fn clouds(x: usize, y: usize) -> usize {
        let mut sum = 0;
        for octave in 0..5usize {
            let size = 64 >> octave;
            let (cx, cy, fx, fy) = (x / size, y / size, x % size, y % size);
            let at = |i, j| (cell(cx + i, cy + j, octave as u64 + 1) >> 56) as usize;
            let top = at(0, 0) * (size - fx) + at(1, 0) * fx;
            let low = at(0, 1) * (size - fx) + at(1, 1) * fx;
            sum += (top * (size - fy) + low * fy) / (size * size) * (16 >> octave);
        }
        sum / 31
    }

    #[must_use]
    pub fn synthetic(pattern: Pattern, width: usize, height: usize) -> Option<Image> {
        let count = width.checked_mul(height).filter(|&n| n > 0 && n <= MAX_PIXELS)?;
        let mut rng = Rng::new(0x4841_4152, 0);
        let mut value = |x: usize, y: usize| match pattern {
            Pattern::Flat => 128,
            Pattern::Ramp => (x + y) * 255 / (width + height - 2).max(1),
            Pattern::Checker => ((x ^ y) & 1) * 255,
            Pattern::Impulse => usize::from(x == width / 2 && y == height / 2) * 255,
            Pattern::TileEdges => 64 + ((x / 32 + y / 32) & 1) * 128,
            Pattern::Bars => {
                let ink = y % 12 < 8 && x % 8 < 6 && cell(x / 2, y / 2, 9) & 1 == 1;
                if ink { 24 } else { 232 }
            }
            Pattern::White => rng.below(256),
            Pattern::Clouds => clouds(x, y),
        };
        let mut pixels = Vec::with_capacity(count);
        for y in 0..height {
            for x in 0..width {
                pixels.push(u8::try_from(value(x, y)).ok()?);
            }
        }
        Image::new(width, height, pixels)
    }
}

pub mod flate {
    #![expect(clippy::cast_possible_truncation, reason = "bit fields are cut out of wider words on purpose")]
    #![expect(clippy::inline_always, reason = "must inline into the target_feature copy")]

    pub const MAX_RATIO: usize = 1032;

    const CRC: [[u32; 256]; 16] = {
        let mut t = [[0; 256]; 16];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut k = 0;
            while k < 8 {
                c = (c >> 1) ^ (0xEDB8_8320 * (c & 1));
                k += 1;
            }
            t[0][i] = c;
            i += 1;
        }
        let mut i = 256;
        while i < 4096 {
            let c = t[i / 256 - 1][i % 256];
            t[i / 256][i % 256] = (c >> 8) ^ t[0][(c & 255) as usize];
            i += 1;
        }
        t
    };

    fn crc_table(mut c: u32, data: &[u8]) -> u32 {
        static TABLE: [[u32; 256]; 16] = CRC;
        let (blocks, rest) = data.as_chunks::<16>();
        for block in blocks {
            let mut b = *block;
            b.iter_mut().zip(c.to_le_bytes()).for_each(|(b, c)| *b ^= c);
            c = b.iter().zip(TABLE.iter().rev()).fold(0, |c, (&b, t)| c ^ t[usize::from(b)]);
        }
        rest.iter().fold(c, |c, &b| (c >> 8) ^ TABLE[0][usize::from(c as u8 ^ b)])
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "pclmulqdq,sse2")]
    fn crc_wide(c: u32, data: &[u8]) -> u32 {
        use core::arch::x86_64::{
            __m128i, _mm_clmulepi64_si128, _mm_cvtsi32_si128, _mm_loadu_si128, _mm_set_epi64x, _mm_storeu_si128,
            _mm_xor_si128,
        };
        let (blocks, rest) = data.as_chunks::<64>();
        let [first, blocks @ ..] = blocks else { return crc_table(c, data) };
        let load = |block: &[u8; 64]| {
            core::array::from_fn::<__m128i, 4, _>(|i| {
                // SAFETY: the block is 64 readable bytes, so all four 16-byte loads stay inside; no alignment needed.
                unsafe { _mm_loadu_si128(block.as_ptr().add(16 * i).cast()) }
            })
        };
        let fold = |x, k, next| {
            let (low, high) = (_mm_clmulepi64_si128::<0x00>(x, k), _mm_clmulepi64_si128::<0x11>(x, k));
            _mm_xor_si128(_mm_xor_si128(low, high), next)
        };
        let mut x = load(first);
        x[0] = _mm_xor_si128(x[0], _mm_cvtsi32_si128(c.cast_signed()));
        let by_64 = _mm_set_epi64x(0x1_C6E4_1596, 0x1_5444_2BD4);
        for block in blocks {
            let next = load(block);
            x = core::array::from_fn(|i| fold(x[i], by_64, next[i]));
        }
        let by_16 = _mm_set_epi64x(0x0_CCAA_009E, 0x1_7519_97D0);
        let last = fold(fold(fold(x[0], by_16, x[1]), by_16, x[2]), by_16, x[3]);
        let mut bytes = [0u8; 16];
        // SAFETY: `bytes` is 16 writable bytes and storeu needs no alignment.
        unsafe { _mm_storeu_si128(bytes.as_mut_ptr().cast(), last) };
        crc_table(crc_table(0, &bytes), rest)
    }

    #[must_use]
    pub fn crc32_portable(data: &[u8]) -> u32 {
        !crc_table(!0, data)
    }

    #[must_use]
    pub fn crc32(data: &[u8]) -> u32 {
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("pclmulqdq") {
            // SAFETY: the feature was just detected, and SSE2 is always present on x86-64.
            return !unsafe { crc_wide(!0, data) };
        }
        crc32_portable(data)
    }

    #[must_use]
    pub fn adler32(data: &[u8]) -> u32 {
        let (mut a, mut b) = (1u32, 0u32);
        for part in data.chunks(5_504) {
            let (blocks, rest) = part.as_chunks::<64>();
            for block in blocks {
                let (mut sum, mut slope) = (0, 0);
                for (&x, weight) in block.iter().zip((1..=64).rev()) {
                    sum += u32::from(x);
                    slope += weight * u32::from(x);
                }
                b += 64 * a + slope;
                a += sum;
            }
            for &x in rest {
                a += u32::from(x);
                b += a;
            }
            a %= 65_521;
            b %= 65_521;
        }
        (b << 16) | a
    }

    const LITERAL: u32 = 1 << 31;
    const DEEPER: u32 = 1 << 30;
    const END: u32 = 1 << 29;
    const BAD: u32 = 1 << 28;

    #[derive(Clone, Copy)]
    enum Alphabet {
        Lengths,
        Symbols,
        Distances,
    }

    fn entry(alphabet: Alphabet, symbol: usize, bits: u32) -> u32 {
        const LENGTH: [u16; 29] = [
            3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227,
            258,
        ];
        const DISTANCE: [u16; 30] = [
            1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097,
            6145, 8193, 12289, 16385, 24577,
        ];
        let s = symbol as u32;
        let copy = |base: u16, extra: u32| (u32::from(base) << 9) | (bits << 5) | (bits + extra);
        match (alphabet, symbol) {
            (Alphabet::Lengths, _) | (Alphabet::Symbols, 0..=255) => LITERAL | (1 << 24) | (s << 8) | bits,
            (Alphabet::Symbols, 256) => END | bits,
            (Alphabet::Symbols, 285) => copy(258, 0),
            (Alphabet::Symbols, 257..285) => copy(LENGTH[symbol - 257], (s - 257).saturating_sub(4) / 4),
            (Alphabet::Distances, 0..=29) => copy(DISTANCE[symbol], s.saturating_sub(2) / 2),
            _ => BAD | bits,
        }
    }

    struct Table<const BITS: usize, const SLOTS: usize>([u32; SLOTS]);

    impl<const BITS: usize, const SLOTS: usize> Table<BITS, SLOTS> {
        const ROOT: usize = 1 << BITS;

        fn new(alphabet: Alphabet, lengths: &[u8]) -> Option<Self> {
            let mut count = [0u32; 16];
            for &n in lengths {
                count[usize::from(n)] += 1;
            }
            count[0] = 0;
            let longest = count.iter().rposition(|&c| c > 0).unwrap_or(0);
            let mut spare = 1u32;
            let (mut next, mut code) = ([0u32; 16], 0);
            for n in 1..16 {
                spare = (2 * spare).checked_sub(count[n])?;
                code = (code + count[n - 1]) << 1;
                next[n] = code;
            }
            if spare > 0 && (longest > 1 || matches!(alphabet, Alphabet::Lengths)) {
                return None;
            }
            let mut slots = [BAD; SLOTS];
            let depth = longest.saturating_sub(BITS);
            let mut end = Self::ROOT;
            for (symbol, &n) in lengths.iter().enumerate().filter(|(_, n)| **n > 0) {
                let bits = usize::from(n);
                let code = (next[bits].reverse_bits() >> (32 - bits)) as usize;
                next[bits] += 1;
                let value = entry(alphabet, symbol, bits as u32);
                if bits <= BITS {
                    slots[code..Self::ROOT].iter_mut().step_by(1 << bits).for_each(|s| *s = value);
                    continue;
                }
                let root = code % Self::ROOT;
                if slots[root] == BAD {
                    slots[root] = DEEPER | ((end as u32) << 9) | depth as u32;
                    end += 1 << depth;
                }
                let base = (slots[root] & !DEEPER) as usize >> 9;
                let branch = slots.get_mut(base..base + (1 << depth))?;
                branch[code >> BITS..].iter_mut().step_by(1 << (bits - BITS)).for_each(|s| *s = value);
            }
            Some(Self(slots))
        }

        fn pair_literals(mut self) -> Self {
            for i in (0..Self::ROOT).rev() {
                let first = self.0[i];
                let second = self.0[i >> (first & 31)];
                let bits = (first & 31) + (second & 31);
                if first & second & LITERAL != 0 && bits as usize <= BITS {
                    self.0[i] = LITERAL | (2 << 24) | ((second & 0xFF00) << 8) | (first & 0xFF00) | bits;
                }
            }
            self
        }

        #[inline(always)]
        const fn root(&self, window: u64) -> u32 {
            self.0[window as usize % Self::ROOT]
        }

        #[inline(always)]
        const fn settle(&self, found: u32, window: u64) -> u32 {
            if found & DEEPER == 0 {
                return found;
            }
            let branch = (window >> BITS) as usize & ((1 << (found & 31)) - 1);
            self.0[((found & !DEEPER) as usize >> 9) + branch]
        }
    }

    struct Bits<'a> {
        input: &'a [u8],
        at: usize,
        window: u64,
        left: u32,
    }

    impl Bits<'_> {
        #[inline(always)]
        fn refill(&mut self) -> Option<()> {
            if let Some(word) = self.input.get(self.at..).and_then(|s| s.first_chunk()) {
                self.window |= u64::from_le_bytes(*word) << self.left;
                self.at += ((63 - self.left) >> 3) as usize;
                self.left |= 0x38;
                return Some(());
            }
            while self.left < 56 {
                self.window |= u64::from(self.input.get(self.at).copied().unwrap_or(0)) << self.left;
                self.at += 1;
                self.left += 8;
            }
            (self.at <= self.input.len() + 16).then_some(())
        }

        #[inline(always)]
        const fn take(&mut self, n: u32) -> u32 {
            let value = self.window & ((1 << n) - 1);
            self.window >>= n;
            self.left -= n;
            value as u32
        }

        #[inline(always)]
        const fn span(&mut self, found: u32) -> usize {
            let value = self.take(found & 31);
            ((found & 0x0FFF_FFFF) >> 9) as usize + (value >> ((found >> 5) & 15)) as usize
        }

        const fn byte(&self) -> usize {
            self.at - (self.left / 8) as usize
        }
    }

    struct Output<'a> {
        bytes: &'a mut [u8],
        at: usize,
    }

    impl Output<'_> {
        #[inline(always)]
        fn literals(&mut self, found: u32) -> Option<()> {
            let rest = self.bytes.get_mut(self.at..)?;
            let count = (found >> 24) as usize & 3;
            if let Some(two) = rest.first_chunk_mut::<2>() {
                *two = [(found >> 8) as u8, (found >> 16) as u8];
            } else if count == 1 {
                *rest.first_mut()? = (found >> 8) as u8;
            } else {
                return None;
            }
            self.at += count;
            Some(())
        }

        #[inline(always)]
        fn copy(&mut self, length: usize, distance: usize) -> Option<()> {
            let (start, room) = (self.at, self.bytes.len() - self.at);
            if distance > start || length > room {
                return None;
            }
            self.at += length;
            if distance >= 16 && room >= length + 16 {
                for to in (start..self.at).step_by(16) {
                    let chunk = *self.bytes[to - distance..].first_chunk::<16>()?;
                    *self.bytes[to..].first_chunk_mut()? = chunk;
                }
            } else if distance == 1 {
                let value = self.bytes[start - 1];
                self.bytes[start..self.at].fill(value);
            } else {
                for to in start..self.at {
                    self.bytes[to] = self.bytes[to - distance];
                }
            }
            Some(())
        }
    }

    type Symbols = Table<11, { 2048 + 143 * 16 }>;
    type Distances = Table<9, { 512 + 15 * 64 }>;

    fn trees(bits: &mut Bits<'_>) -> Option<(Symbols, Distances)> {
        const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
        let symbols = bits.take(5) as usize + 257;
        let total = symbols + bits.take(5) as usize + 1;
        let listed = bits.take(4) as usize + 4;
        if symbols > 286 || total > symbols + 30 {
            return None;
        }
        let mut lengths = [0u8; 19];
        for &i in &ORDER[..listed] {
            bits.refill()?;
            lengths[i] = bits.take(3) as u8;
        }
        let codes = Table::<7, 128>::new(Alphabet::Lengths, &lengths)?;
        let (mut lengths, mut at) = ([0u8; 316], 0);
        while at < total {
            bits.refill()?;
            let found = codes.root(bits.window);
            bits.take(found & 31);
            let (value, run) = match (found >> 8) as u8 {
                16 => (lengths[at.checked_sub(1)?], 3 + bits.take(2)),
                17 => (0, 3 + bits.take(3)),
                18 => (0, 11 + bits.take(7)),
                n => (n, 1),
            };
            lengths[..total].get_mut(at..at + run as usize)?.fill(value);
            at += run as usize;
        }
        if lengths[256] == 0 {
            return None;
        }
        let (symbols, distances) = lengths[..total].split_at(symbols);
        Some((Table::new(Alphabet::Symbols, symbols)?, Table::new(Alphabet::Distances, distances)?))
    }

    fn fixed_trees() -> Option<(Symbols, Distances)> {
        let lengths: [u8; 288] = core::array::from_fn(|i| match i {
            0..144 | 280.. => 8,
            144..256 => 9,
            _ => 7,
        });
        Some((Table::new(Alphabet::Symbols, &lengths)?, Table::new(Alphabet::Distances, &[5; 32])?))
    }

    #[inline(always)]
    fn body(bits: &mut Bits<'_>, out: &mut Output<'_>, trees: &(Symbols, Distances)) -> Option<()> {
        let (symbols, distances) = trees;
        loop {
            bits.refill()?;
            let mut found = symbols.root(bits.window);
            for _ in 0..3 {
                if found & LITERAL == 0 {
                    break;
                }
                out.literals(found)?;
                bits.take(found & 31);
                found = symbols.root(bits.window);
            }
            found = symbols.settle(found, bits.window);
            if found & LITERAL != 0 {
                out.literals(found)?;
                bits.take(found & 31);
                continue;
            }
            if found & BAD != 0 {
                return None;
            }
            if found & END != 0 {
                bits.take(found & 31);
                return Some(());
            }
            let length = bits.span(found);
            bits.refill()?;
            found = distances.settle(distances.root(bits.window), bits.window);
            if found & BAD != 0 {
                return None;
            }
            out.copy(length, bits.span(found))?;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "bmi1,bmi2")]
    fn body_bmi(bits: &mut Bits<'_>, out: &mut Output<'_>, trees: &(Symbols, Distances)) -> Option<()> {
        body(bits, out, trees)
    }

    #[must_use]
    pub fn inflate(input: &[u8], out: &mut [u8]) -> Option<usize> {
        #[cfg(target_arch = "x86_64")]
        let bmi = is_x86_feature_detected!("bmi1") && is_x86_feature_detected!("bmi2");
        let mut bits = Bits { input, at: 0, window: 0, left: 0 };
        let mut out = Output { bytes: out, at: 0 };
        loop {
            bits.refill()?;
            let last = bits.take(1) == 1;
            let trees = match bits.take(2) {
                0 => {
                    bits.take(bits.left % 8);
                    bits.refill()?;
                    let size = bits.take(16);
                    if bits.take(16) != size ^ 0xFFFF {
                        return None;
                    }
                    let (from, size) = (bits.byte(), size as usize);
                    out.bytes.get_mut(out.at..out.at + size)?.copy_from_slice(input.get(from..from + size)?);
                    out.at += size;
                    bits = Bits { input, at: from + size, window: 0, left: 0 };
                    None
                }
                1 => Some(fixed_trees()?),
                2 => Some(trees(&mut bits)?),
                _ => return None,
            };
            if let Some((symbols, distances)) = trees {
                let trees = (symbols.pair_literals(), distances);
                #[cfg(target_arch = "x86_64")]
                if bmi {
                    // SAFETY: `bmi` is true only when both features were detected above.
                    unsafe { body_bmi(&mut bits, &mut out, &trees) }?;
                } else {
                    body(&mut bits, &mut out, &trees)?;
                }
                #[cfg(not(target_arch = "x86_64"))]
                body(&mut bits, &mut out, &trees)?;
            }
            if last {
                return (bits.byte() <= input.len() && out.at == out.bytes.len()).then(|| bits.byte());
            }
        }
    }
}

pub mod zip {
    use crate::flate::{MAX_RATIO, crc32, inflate};

    const MAX_MEMBERS: usize = 1024;
    pub const MAX_BYTES: usize = 1 << 27;

    #[derive(Clone, Copy, Debug)]
    pub struct Member<'a> {
        pub name: &'a str,
        pub size: usize,
        data: &'a [u8],
        crc: u32,
        deflated: bool,
    }

    fn field<const N: usize>(bytes: &[u8], at: usize) -> Option<usize> {
        let field = bytes.get(at..)?.first_chunk::<N>()?;
        Some(field.iter().rev().fold(0, |value, &b| (value << 8) | usize::from(b)))
    }

    #[must_use]
    pub fn members(file: &[u8]) -> Option<Vec<Member<'_>>> {
        let floor = file.len().saturating_sub(22 + 0xFFFF);
        let end = (floor..=file.len().checked_sub(22)?)
            .rev()
            .find(|&at| file[at..].starts_with(b"PK\x05\x06") && field::<2>(file, at + 20) == Some(file.len() - at - 22))?;
        let count = field::<2>(file, end + 10)?;
        let start = field::<4>(file, end + 16)?;
        let mut rest = file.get(start..start + field::<4>(file, end + 12)?).filter(|_| count <= MAX_MEMBERS)?;
        let mut list = Vec::with_capacity(count);
        for _ in 0..count {
            let method = field::<2>(rest, 10)?;
            if !rest.starts_with(b"PK\x01\x02") || field::<2>(rest, 8)? & 1 != 0 || !matches!(method, 0 | 8) {
                return None;
            }
            let (packed, size, name) = (field::<4>(rest, 20)?, field::<4>(rest, 24)?, field::<2>(rest, 28)?);
            let local = file.get(field::<4>(rest, 42)?..)?;
            if !local.starts_with(b"PK\x03\x04") || field::<2>(local, 8)? != method {
                return None;
            }
            let data = 30 + field::<2>(local, 26)? + field::<2>(local, 28)?;
            list.push(Member {
                name: core::str::from_utf8(rest.get(46..46 + name)?).ok()?,
                size,
                data: local.get(data..data + packed)?,
                crc: u32::try_from(field::<4>(rest, 16)?).ok()?,
                deflated: method == 8,
            });
            rest = rest.get(46 + name + field::<2>(rest, 30)? + field::<2>(rest, 32)?..)?;
        }
        Some(list)
    }

    impl Member<'_> {
        #[must_use]
        pub fn read(&self) -> Option<Vec<u8>> {
            if self.size > MAX_BYTES || self.size / MAX_RATIO > self.data.len() {
                return None;
            }
            let bytes = if self.deflated {
                let mut out = vec![0; self.size];
                (inflate(self.data, &mut out)? == self.data.len()).then_some(out)?
            } else {
                (self.data.len() == self.size).then(|| self.data.to_vec())?
            };
            (crc32(&bytes) == self.crc).then_some(bytes)
        }
    }
}

pub mod wave {
    use crate::modem::LEVEL;
    use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, PI};

    pub const SAMPLES: usize = 4;
    pub const DELAY: usize = 16;
    pub const TAPS: usize = SAMPLES * DELAY + 1;
    const ROLL_OFF: f64 = 0.25;
    const PART: usize = 512;
    const LANES: usize = 64;

    fn fast() -> bool {
        #[cfg(target_arch = "x86_64")]
        return is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma");
        #[cfg(not(target_arch = "x86_64"))]
        false
    }

    /// The uncut pulse, `x >= 0` symbols from its centre.
    fn pulse_at(x: f64) -> f64 {
        let ramp = 4.0 * ROLL_OFF * x;
        if x < 1e-9 {
            return 1.0 - ROLL_OFF + 4.0 * ROLL_OFF / PI;
        }
        if (ramp - 1.0).abs() < 1e-9 {
            let (sin, cos) = (FRAC_PI_4 / ROLL_OFF).sin_cos();
            return ROLL_OFF * FRAC_1_SQRT_2 * (1.0 + 2.0 / PI).mul_add(sin, (1.0 - 2.0 / PI) * cos);
        }
        let (low, high) = (PI * x * (1.0 - ROLL_OFF), PI * x * (1.0 + ROLL_OFF));
        ramp.mul_add(high.cos(), low.sin()) / (PI * x * ramp.mul_add(-ramp, 1.0))
    }

    /// The pulse sampled `late` samples after each grid point, with unit energy.
    #[must_use]
    pub fn late_pulse(late: f64) -> [f64; TAPS + 1] {
        let mut at = -f64::from(u8::try_from(TAPS / 2).unwrap_or(0)) - late;
        let taps = [0.0; TAPS + 1].map(|_: f64| {
            at += 1.0;
            pulse_at((at - 1.0).abs() / 4.0)
        });
        let size = taps.iter().map(|t| t * t).sum::<f64>().sqrt();
        taps.map(|t| t / size)
    }

    #[must_use]
    pub fn pulse() -> [f64; TAPS] {
        let half: Vec<f64> = (0..=u8::MAX).take(TAPS / 2 + 1).map(|i| pulse_at(f64::from(i) / 4.0)).collect();
        let taps: [f64; TAPS] = core::array::from_fn(|i| half[i.abs_diff(TAPS / 2)]);
        let size = taps.iter().map(|t| t * t).sum::<f64>().sqrt();
        taps.map(|t| t / size)
    }

    type Steps = [[[[f32; 2 * SAMPLES]; 64]; 3]; 2];

    #[derive(Clone, Debug)]
    pub struct Shaper {
        steps: Box<Steps>,
        recent: [u32; 2],
        fast: bool,
    }

    impl Default for Shaper {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Shaper {
        #[must_use]
        #[expect(clippy::cast_possible_truncation, reason = "the signal chain is f32")]
        pub fn portable() -> Self {
            let taps = pulse();
            let mut steps: Box<Steps> = Box::new([[[[0.0; 2 * SAMPLES]; 64]; 3]; 2]);
            for (rail, groups) in steps.iter_mut().enumerate() {
                for (group, rows) in groups.iter_mut().enumerate() {
                    for (bits, row) in rows.iter_mut().enumerate() {
                        for (phase, out) in row.iter_mut().skip(rail).step_by(2).enumerate() {
                            let part = (0..6).filter_map(|i| {
                                let tap = taps.get(SAMPLES * (6 * group + i) + phase)?;
                                Some(if (bits >> i) & 1 == 1 { -tap } else { *tap })
                            });
                            *out = (part.sum::<f64>() * f64::from(LEVEL)) as f32;
                        }
                    }
                }
            }
            Self { steps, recent: [0; 2], fast: false }
        }

        #[must_use]
        pub fn new() -> Self {
            Self { fast: fast(), ..Self::portable() }
        }

        /// # Panics
        /// If `out` does not hold exactly 32 values per byte.
        pub fn shape(&mut self, bytes: &[u8], out: &mut [f32]) {
            assert_eq!(bytes.len() * 8 * SAMPLES, out.len());
            #[cfg(target_arch = "x86_64")]
            if self.fast {
                // SAFETY: `fast` is private and only `new` sets it, after detecting both features.
                unsafe { shape_fast(&self.steps, &mut self.recent, bytes, out) };
                return;
            }
            shape(&self.steps, &mut self.recent, bytes, out);
        }
    }

    #[inline(always)]
    #[expect(clippy::inline_always, reason = "must inline into the target_feature copy")]
    fn shape(steps: &Steps, recent: &mut [u32; 2], bytes: &[u8], out: &mut [f32]) {
        let [mut real, mut imag] = *recent;
        let add = |a: &[f32; 2 * SAMPLES], b: &[f32; 2 * SAMPLES]| core::array::from_fn(|n| a[n] + b[n]);
        let pick = |rail: usize, group: usize, bits: u32| &steps[rail][group][(bits >> (6 * group)) as usize % 64];
        for (&byte, out) in bytes.iter().zip(out.as_chunks_mut::<{ 8 * SAMPLES }>().0) {
            let mut bits = u32::from(byte);
            for out in out.as_chunks_mut::<{ 2 * SAMPLES }>().0 {
                real = (real << 1) | (bits & 1);
                imag = (imag << 1) | ((bits >> 1) & 1);
                bits >>= 2;
                let near = [pick(0, 0, real), pick(0, 1, real), pick(0, 2, real)];
                let far = [pick(1, 0, imag), pick(1, 1, imag), pick(1, 2, imag)];
                let (left, right) = (add(near[0], near[1]), add(near[2], far[0]));
                *out = add(&add(&left, &right), &add(far[1], far[2]));
            }
        }
        *recent = [real, imag];
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    fn shape_fast(steps: &Steps, recent: &mut [u32; 2], bytes: &[u8], out: &mut [f32]) {
        shape(steps, recent, bytes, out);
    }

    type Rails = [[f32; 2 * DELAY + PART]; SAMPLES];

    #[derive(Clone, Debug)]
    pub struct Matched {
        taps: [f32; TAPS],
        rails: Box<Rails>,
        fast: bool,
    }

    impl Default for Matched {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Matched {
        #[must_use]
        #[expect(clippy::cast_possible_truncation, reason = "the signal chain is f32")]
        pub fn portable() -> Self {
            let taps = pulse().map(|t| t as f32);
            Self { taps, rails: Box::new([[0.0; 2 * DELAY + PART]; SAMPLES]), fast: false }
        }

        #[must_use]
        pub fn new() -> Self {
            Self { fast: fast(), ..Self::portable() }
        }

        /// # Panics
        /// If `samples` is not whole symbols, or `out` does not hold exactly two values per symbol.
        pub fn receive(&mut self, samples: &[f32], out: &mut [f32]) {
            assert!(samples.len() == SAMPLES * out.len() && out.len().is_multiple_of(2));
            for (samples, out) in samples.chunks(SAMPLES * PART).zip(out.chunks_mut(PART)) {
                self.part(samples, out);
                for rail in &mut *self.rails {
                    rail.copy_within(out.len()..out.len() + 2 * DELAY, 0);
                }
            }
        }

        fn part(&mut self, samples: &[f32], out: &mut [f32]) {
            #[cfg(target_arch = "x86_64")]
            if self.fast {
                // SAFETY: `fast` is private and only `new` sets it, after detecting both features.
                unsafe { receive_fast(&self.taps, &mut self.rails, samples, out) };
                return;
            }
            receive(&self.taps, &mut self.rails, samples, out);
        }
    }

    #[inline(always)]
    #[expect(clippy::inline_always, reason = "must inline into the target_feature copy")]
    fn receive(taps: &[f32; TAPS], rails: &mut Rails, samples: &[f32], out: &mut [f32]) {
        for (n, symbol) in samples.as_chunks::<{ 2 * SAMPLES }>().0.iter().enumerate() {
            for (rail, pair) in rails.iter_mut().zip(symbol.as_chunks::<2>().0) {
                rail[2 * (DELAY + n)..][..2].copy_from_slice(pair);
            }
        }
        for (k, out) in out.chunks_mut(LANES).enumerate() {
            let view = |tap: usize| -> &[f32; LANES] {
                let rail = &rails[tap % SAMPLES][LANES * k + 2 * (tap / SAMPLES)..];
                rail.first_chunk().expect("the rail is one delay longer than a part")
            };
            let mut sum = view(TAPS / 2).map(|x| x * taps[TAPS / 2]);
            for (i, tap) in taps[..TAPS / 2].iter().enumerate() {
                let (early, late) = (view(i), view(TAPS - 1 - i));
                for ((sum, a), b) in sum.iter_mut().zip(early).zip(late) {
                    *sum = tap.mul_add(a + b, *sum);
                }
            }
            out.copy_from_slice(&sum[..out.len()]);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    fn receive_fast(taps: &[f32; TAPS], rails: &mut Rails, samples: &[f32], out: &mut [f32]) {
        receive(taps, rails, samples, out);
    }
}

pub mod modem {
    use crate::rng::{Noise, Rng};
    use crate::wave::{DELAY, Matched, SAMPLES, Shaper};
    use std::sync::atomic::{AtomicU64, Ordering};

    pub const LEVEL: f32 = core::f32::consts::FRAC_1_SQRT_2;
    pub const BLOCK_BITS: usize = 2048;
    pub const JOB_BITS: u64 = 1 << 22;

    /// # Panics
    /// If `out` does not hold exactly eight values per byte.
    pub fn modulate(bytes: &[u8], out: &mut [f32]) {
        assert_eq!(bytes.len() * 8, out.len());
        for (&byte, out) in bytes.iter().zip(out.as_chunks_mut::<8>().0) {
            *out = core::array::from_fn(|i| {
                f32::from_bits(LEVEL.to_bits() | (u32::from(byte) << (31 - i)) & 0x8000_0000)
            });
        }
    }

    /// # Panics
    /// If `received` does not hold exactly eight values per byte.
    pub fn demodulate(received: &[f32], out: &mut [u8]) {
        assert_eq!(out.len() * 8, received.len());
        for (byte, received) in out.iter_mut().zip(received.as_chunks::<8>().0) {
            *byte = received.iter().rev().fold(0, |byte, x| (byte << 1) | u8::from(x.is_sign_negative()));
        }
    }

    #[must_use]
    #[expect(clippy::cast_possible_truncation, reason = "the signal chain is f32")]
    pub fn noise_level(es_n0_db: f64) -> f32 {
        (10f64.powf(-es_n0_db / 10.0) / 2.0).sqrt() as f32
    }

    pub fn add_noise(signal: &mut [f32], noise: &[f32], level: f32) {
        for (x, n) in signal.iter_mut().zip(noise) {
            *x += level * n;
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Link {
        Symbols,
        Waveform,
    }

    struct Received {
        sent: [f32; BLOCK_BITS],
        clean: [f32; BLOCK_BITS],
        noise: [f32; BLOCK_BITS],
    }

    #[inline(always)]
    #[expect(clippy::inline_always, reason = "must inline into the target_feature copy")]
    fn flips(r: &Received, levels: &[f32], errors: &mut [u64]) {
        let (sent, clean, noise) = (r.sent.as_chunks::<128>().0, r.clean.as_chunks().0, r.noise.as_chunks().0);
        for ((sent, clean), noise) in sent.iter().zip(clean).zip(noise) {
            let clean: &[f32; 128] = clean;
            let noise: &[f32; 128] = noise;
            for (&level, errors) in levels.iter().zip(&mut *errors) {
                let flipped = |((s, c), n): ((&f32, &f32), &f32)| ((c + level * n).to_bits() ^ s.to_bits()) >> 31;
                *errors += u64::from(sent.iter().zip(clean).zip(noise).map(flipped).sum::<u32>());
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f,avx512dq")]
    fn flips_wide(r: &Received, levels: &[f32], errors: &mut [u64]) {
        flips(r, levels, errors);
    }

    fn job(link: Link, stream: u64, levels: &[f32]) -> Vec<u64> {
        const BYTES: usize = BLOCK_BITS / 8;
        const LATE: usize = DELAY / 4;
        let (mut noise, mut data) = (Noise::new(1, stream), Rng::new(2, stream));
        let (mut shaper, mut signal, mut hiss) = (Shaper::new(), Matched::new(), Matched::new());
        let mut samples = vec![0.0; SAMPLES * BLOCK_BITS];
        let mut bytes = [0u8; LATE + BYTES];
        let mut r = Received { sent: [0.0; BLOCK_BITS], clean: [0.0; BLOCK_BITS], noise: [0.0; BLOCK_BITS] };
        let mut errors = vec![0; levels.len()];
        for block in 0..=JOB_BITS / BLOCK_BITS as u64 {
            bytes.copy_within(BYTES.., 0);
            bytes[LATE..].as_chunks_mut().0.iter_mut().for_each(|b| *b = data.next().to_le_bytes());
            match link {
                Link::Symbols => {
                    modulate(&bytes[LATE..], &mut r.sent);
                    r.clean = r.sent;
                    noise.fill(&mut r.noise);
                }
                Link::Waveform => {
                    modulate(&bytes[..BYTES], &mut r.sent);
                    shaper.shape(&bytes[LATE..], &mut samples);
                    signal.receive(&samples, &mut r.clean);
                    noise.fill(&mut samples);
                    hiss.receive(&samples, &mut r.noise);
                }
            }
            if block == 0 {
                continue;
            }
            #[cfg(target_arch = "x86_64")]
            if noise.is_wide() {
                // SAFETY: `is_wide` is true only when AVX-512 F and DQ were detected.
                unsafe { flips_wide(&r, levels, &mut errors) };
                continue;
            }
            flips(&r, levels, &mut errors);
        }
        errors
    }

    #[must_use]
    pub fn count_errors(link: Link, levels: &[f32], jobs: u64, threads: usize) -> Vec<u64> {
        let next = AtomicU64::new(0);
        let totals: Vec<AtomicU64> = levels.iter().map(|_| AtomicU64::new(0)).collect();
        std::thread::scope(|s| {
            for _ in 0..threads.max(1) {
                s.spawn(|| {
                    loop {
                        let stream = next.fetch_add(1, Ordering::Relaxed);
                        if stream >= jobs {
                            break;
                        }
                        for (total, n) in totals.iter().zip(job(link, stream, levels)) {
                            total.fetch_add(n, Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        totals.into_iter().map(AtomicU64::into_inner).collect()
    }

    #[must_use]
    pub fn tail_probability(x: f64) -> f64 {
        const STEPS: u32 = 256;
        if x.abs() < 2.0 {
            let mut term = x * (-x * x / 2.0).exp() / core::f64::consts::TAU.sqrt();
            let mut sum = 0.0;
            for odd in (3..64u32).step_by(2) {
                sum += term;
                term *= x * x / f64::from(odd);
            }
            return 0.5 - sum;
        }
        if x < 0.0 {
            return 1.0 - tail_probability(-x);
        }
        let height = |i: u32| {
            let sine = (f64::from(i) * core::f64::consts::FRAC_PI_2 / f64::from(STEPS)).sin();
            (-x * x / (2.0 * sine * sine)).exp()
        };
        ((1..STEPS).map(height).sum::<f64>() + height(STEPS) / 2.0) / f64::from(2 * STEPS)
    }
}

pub mod codec {
    #![expect(clippy::inline_always, reason = "must inline into the target_feature copies")]
    #![expect(clippy::cast_possible_truncation, reason = "the format bounds every level, size and share well below 16 bits")]
    #![expect(clippy::suboptimal_flops, reason = "without the FMA feature, mul_add is a slow library call")]
    use crate::image::Image;
    use std::sync::LazyLock;
    use core::arch::x86_64::{
        __m128i, __m256i, __m512i, _mm_add_epi32, _mm_and_si128, _mm_andnot_si128, _mm_castps_si128, _mm_castsi128_ps, _mm_cmpgt_epi32, _mm_dpbusd_epi32,
        _mm_loadu_si128, _mm_min_epu32, _mm_movemask_epi8, _mm_or_si128, _mm_permutevar_ps, _mm_set1_epi32, _mm_setr_epi32, _mm_setzero_si128, _mm_shuffle_epi32,
        _mm_slli_epi32, _mm_srli_epi32, _mm_storeu_si128, _mm_sub_epi32, _mm256_add_epi32, _mm256_castsi128_si256, _mm256_castsi256_si128,
        _mm256_extracti128_si256, _mm256_permutevar8x32_epi32, _mm256_setr_epi32, _mm256_slli_epi32, _mm512_castsi256_si512,
        _mm512_castsi512_si256, _mm512_loadu_si512, _mm512_permutex2var_epi32, _mm512_permutexvar_epi8,
    };

    pub const TILE: usize = 32;
    pub const STEPS: u8 = 16;
    /// Sixteen for each kind of band, eight for each half of the quantiser, and twelve for the mean.
    ///
    /// The kinds are details and diagonal details, then the same two for the coarsest scale of the base and for the rest of it.
    pub const TABLES: usize = MEANS + 12;
    const MEANS: usize = 6 * 2 * CONTEXTS;
    pub const TABLE_SETS: usize = 2;
    pub const SYMBOLS: usize = 16;
    const CONTEXTS: usize = 8;
    const ESCAPE: u16 = 15;
    const LONGEST: u32 = 11;
    const FULL: u32 = 1 << 12;
    const LOW: u32 = 1 << 15;
    /// What a 256th of a bit costs in squared 64ths of a step, times 256.
    const PRICE: u32 = 480;
    const ROWS: usize = 1 << 10;
    const FAR: u32 = 1 << 13;
    const NEVER: u32 = 200_000;

    const fn places<const SIZE: usize>(edges: [usize; CONTEXTS - 1]) -> [u8; SIZE] {
        let (mut out, mut i) = ([0; SIZE], 0);
        while i < SIZE * edges.len() {
            out[i / edges.len()] += (edges[i % edges.len()] <= i / edges.len()) as u8;
            i += 1;
        }
        out
    }

    const EDGES: [usize; 7] = [1, 3, 6, 12, 21, 36, 58];
    const PLACE: [u8; 64] = places(EDGES);
    const BASE_PLACE: [u8; 256] = places([2, 5, 10, 20, 40, 78, 150]);

    pub type Counts = [[u64; SYMBOLS]; TABLES];
    type Levels = [i16; TILE * TILE];

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Layer {
        Base,
        Middle,
        Fine,
    }

    impl Layer {
        pub const ALL: [Self; 3] = [Self::Base, Self::Middle, Self::Fine];

        const fn side(self) -> usize {
            match self {
                Self::Base | Self::Middle => 8,
                Self::Fine => 16,
            }
        }

        const fn span(self) -> core::ops::Range<usize> {
            match self {
                Self::Base => 0..64,
                Self::Middle => 64..256,
                Self::Fine => 256..1024,
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Packet<'a> {
        pub layer: Layer,
        pub step: u8,
        pub tiles: &'a [usize],
    }

    #[must_use]
    pub fn step_size(step: u8) -> f32 {
        const THIRDS: [f32; 3] = [4.0, 5.039_684, 6.349_604];
        THIRDS[usize::from(step % 3)] * f32::from(1u16 << (step / 3).min(15))
    }

    #[derive(Clone, Copy)]
    struct Share {
        inverse: u64,
        limit: u32,
        start: u16,
        rest: u16,
    }

    #[repr(C, align(64))]
    struct Row([u32; 32]);

    /// The cheapest level near `target` whose size is even or odd, and its cost.
    fn weigh(target: u32, (ruler, odd): (u32, u32), prices: &[u32; SYMBOLS]) -> (u64, u16) {
        let middle = (target + 32 * ruler + 32) >> 6;
        let sizes = if middle % 2 == odd { [middle, odd * middle, middle] } else { [middle + 1, middle.max(2) - 1, odd * (middle + 1)] };
        let cost = |size: u32| {
            let level = (2 * size).saturating_sub(ruler);
            let miss = u64::from(target.abs_diff(32 * level));
            let (symbol, more) = if size < ESCAPE.into() { (size, 0) } else { (ESCAPE.into(), 2 * (size - u32::from(ESCAPE) + 1).ilog2() + 1) };
            (miss * miss + u64::from(more * PRICE + prices[symbol as usize]), level as u16)
        };
        sizes.into_iter().filter(|size| size % 2 == odd).map(cost).min_by_key(|one| one.0).unwrap_or((u64::MAX, 0))
    }

    impl Row {
        fn new(target: u32, prices: &[[u32; SYMBOLS]]) -> Self {
            Self(core::array::from_fn(|i| {
                let (cost, level) = weigh(target, (i as u32 / 8 % 2, i as u32 / 16), &prices[i % 16]);
                (cost as u32) << 12 | u32::from(level) << 2
            }))
        }
    }

    impl Row {
        #[inline(always)]
        fn far(target: u32, prices: &[[u32; SYMBOLS]]) -> Self {
            let mut out = Self([0; 32]);
            for (i, out) in out.0.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let (ruler, odd) = (i as u32 % 2, i as u32 / 2);
                let middle = (target + 32 * ruler + 32) >> 6;
                let try_size = |size: u32| {
                    let level = 2 * size - ruler;
                    let miss = target.abs_diff(32 * level);
                    (miss * miss + (2 * (size - u32::from(ESCAPE) + 1).ilog2() + 1) * PRICE) << 12 | level << 2
                };
                let best = if middle % 2 == odd {
                    try_size(middle)
                } else {
                    let (above, below) = (try_size(middle + 1), try_size(middle - 1));
                    if below >> 12 < above >> 12 { below } else { above }
                };
                let from = 8 * ruler as usize;
                *out = core::array::from_fn(|k| best + (prices[from + k][ESCAPE as usize] << 12));
            }
            out
        }
    }

    pub struct Tables {
        starts: [[u16; SYMBOLS]; TABLES],
        prices: [[u32; SYMBOLS]; TABLES],
        shares: [[Share; SYMBOLS]; TABLES],
        /// For details and for diagonal details.
        rows: [Vec<Row>; 2],
    }

    impl Tables {
        /// # Panics
        /// If a table has an empty slot or doesn't add up to 4096.
        #[must_use]
        #[expect(clippy::large_stack_arrays, reason = "made once")]
        pub fn new(sizes: &[[u16; SYMBOLS]; TABLES]) -> Self {
            const NONE: Share = Share { inverse: 0, limit: 0, start: 0, rest: 0 };
            let (mut starts, mut prices, mut shares) = ([[0; SYMBOLS]; TABLES], [[0; SYMBOLS]; TABLES], [[NONE; SYMBOLS]; TABLES]);
            for (t, sizes) in sizes.iter().enumerate() {
                let mut start = 0;
                for (s, &share) in sizes.iter().enumerate() {
                    assert!(share > 0, "every symbol needs a slot");
                    starts[t][s] = start;
                    prices[t][s] = (12 * 256 - log2_fixed(share.into()) + if s == 0 { 0 } else { 256 }) * PRICE / 256;
                    shares[t][s] = Share { inverse: (1 << 35) / u64::from(share) + 1, limit: u32::from(share) << 11, start, rest: FULL as u16 - share };
                    start += share;
                }
                assert!(u32::from(start) == FULL, "each table must fill 4096 slots");
            }
            let rows = [0, 1].map(|kind| (0..ROWS as u32).map(|target| Row::new(target, &prices[16 * kind..])).collect());
            Self { starts, prices, shares, rows }
        }

        #[inline(always)]
        fn row<'a>(&'a self, (target, kind): (u32, usize), far: &'a mut Option<Row>) -> &'a Row {
            self.rows[kind].get(target as usize).unwrap_or_else(|| far.insert(Row::far(target, &self.prices[16 * kind..])))
        }

        #[must_use]
        pub fn shares(&self) -> [[u16; SYMBOLS]; TABLES] {
            self.shares.map(|row| row.map(|s| FULL as u16 - s.rest))
        }

        #[must_use]
        pub fn sizes(counts: &Counts) -> [[u16; SYMBOLS]; TABLES] {
            counts.map(|row| {
                let total = row.iter().sum::<u64>().max(1);
                let mut out = row.map(|n| (n * u64::from(FULL) / total).max(1) as u16);
                let most = (0..SYMBOLS).max_by_key(|&s| out[s]).unwrap_or(0);
                let rest: u16 = (0..SYMBOLS).filter(|&s| s != most).map(|s| out[s]).sum();
                out[most] = FULL as u16 - rest;
                out
            })
        }
    }

    const fn log2_fixed(x: u64) -> u32 {
        let whole = x.ilog2();
        let mut mantissa = (x << 31) >> whole;
        let mut out = whole;
        let mut i = 0;
        while i < 8 {
            mantissa = (mantissa * mantissa) >> 31;
            out *= 2;
            if mantissa >= 1 << 32 {
                mantissa >>= 1;
                out += 1;
            }
            i += 1;
        }
        out
    }

    /// One set for rich packets and one for smooth ones, learned from photos.
    const SHARES: [[[u16; SYMBOLS]; MEANS]; TABLE_SETS] = [
        [
            [4047, 31, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3386, 637, 49, 11, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3073, 870, 101, 27, 10, 4, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2185, 1648, 181, 51, 14, 5, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1520, 1944, 413, 130, 46, 19, 10, 4, 2, 2, 1, 1, 1, 1, 1, 1],
            [1305, 1430, 709, 341, 157, 73, 34, 20, 10, 6, 4, 1, 2, 1, 1, 2],
            [760, 1143, 740, 536, 357, 224, 128, 78, 44, 30, 19, 12, 9, 5, 1, 10],
            [347, 681, 534, 450, 369, 335, 270, 206, 174, 138, 119, 84, 72, 55, 34, 228],
            [3868, 1, 193, 18, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3718, 1, 301, 44, 16, 5, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3686, 1, 298, 73, 22, 5, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3114, 1, 754, 140, 50, 17, 8, 3, 2, 1, 1, 1, 1, 1, 1, 1],
            [2502, 1, 1047, 344, 115, 45, 19, 10, 4, 3, 1, 1, 1, 1, 1, 1],
            [1, 1914, 1024, 605, 292, 124, 61, 30, 17, 10, 7, 4, 2, 1, 1, 3],
            [1, 1310, 882, 665, 482, 309, 193, 102, 58, 33, 18, 13, 8, 5, 5, 12],
            [1, 675, 596, 478, 429, 379, 326, 269, 222, 170, 138, 81, 68, 57, 41, 166],
            [4081, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3835, 240, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3418, 614, 44, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2724, 1252, 85, 20, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1830, 1933, 232, 61, 21, 7, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1624, 1531, 564, 214, 88, 36, 19, 8, 4, 2, 1, 1, 1, 1, 1, 1],
            [1045, 1311, 772, 437, 232, 124, 71, 41, 21, 15, 10, 7, 3, 1, 1, 5],
            [452, 784, 634, 463, 385, 293, 224, 182, 142, 113, 82, 76, 57, 45, 27, 137],
            [4055, 1, 27, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3975, 1, 103, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3928, 1, 140, 14, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3614, 1, 386, 64, 16, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3094, 1, 747, 172, 48, 19, 5, 2, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 2415, 1028, 398, 139, 61, 25, 12, 6, 4, 2, 1, 1, 1, 1, 1],
            [1, 1649, 1046, 646, 365, 177, 97, 45, 32, 15, 8, 5, 1, 3, 3, 3],
            [1, 880, 727, 557, 462, 315, 257, 184, 120, 116, 97, 70, 61, 51, 49, 149],
            [1370, 617, 428, 282, 222, 167, 134, 102, 88, 80, 59, 52, 42, 46, 28, 379],
            [591, 767, 547, 378, 329, 292, 159, 109, 101, 119, 58, 80, 52, 31, 54, 429],
            [599, 812, 409, 414, 304, 212, 203, 52, 196, 67, 136, 50, 78, 48, 21, 495],
            [403, 678, 418, 351, 201, 307, 182, 165, 140, 97, 103, 109, 111, 94, 4, 733],
            [344, 433, 423, 263, 287, 164, 221, 171, 131, 258, 87, 67, 60, 101, 7, 1079],
            [225, 323, 303, 318, 171, 152, 137, 143, 161, 101, 135, 137, 100, 86, 98, 1506],
            [209, 288, 80, 151, 70, 107, 137, 266, 182, 131, 84, 129, 30, 190, 62, 1980],
            [12, 260, 144, 211, 19, 99, 47, 35, 65, 74, 50, 74, 1, 53, 5, 2947],
            [194, 743, 629, 371, 326, 325, 8, 274, 38, 81, 36, 126, 54, 28, 102, 761],
            [69, 1253, 664, 535, 304, 201, 161, 141, 142, 77, 73, 76, 25, 52, 14, 309],
            [211, 563, 776, 315, 299, 312, 210, 234, 157, 81, 119, 63, 97, 79, 3, 577],
            [61, 667, 460, 476, 371, 206, 210, 206, 143, 147, 131, 99, 46, 102, 62, 709],
            [1, 482, 420, 341, 232, 293, 245, 201, 143, 102, 200, 125, 91, 111, 86, 1023],
            [205, 118, 420, 139, 275, 202, 214, 174, 46, 163, 64, 153, 116, 38, 56, 1713],
            [1, 234, 429, 334, 193, 199, 203, 8, 1, 81, 102, 17, 115, 1, 37, 2141],
            [77, 1, 264, 165, 300, 295, 75, 302, 117, 121, 217, 57, 48, 136, 56, 1865],
            [4076, 3, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1887, 481, 1123, 1, 63, 1, 1, 531, 1, 1, 1, 1, 1, 1, 1, 1],
            [1463, 1759, 273, 350, 38, 192, 1, 1, 1, 1, 5, 1, 8, 1, 1, 1],
            [2047, 1044, 595, 188, 50, 83, 20, 21, 2, 9, 4, 1, 4, 1, 1, 26],
            [1002, 1380, 689, 351, 237, 209, 63, 38, 43, 19, 11, 1, 15, 19, 1, 18],
            [773, 1013, 610, 393, 360, 249, 179, 100, 105, 95, 19, 48, 31, 17, 7, 97],
            [496, 571, 608, 565, 400, 345, 215, 109, 140, 71, 138, 36, 80, 24, 51, 247],
            [292, 433, 296, 278, 306, 231, 206, 198, 200, 114, 101, 80, 120, 103, 60, 1078],
            [3076, 1, 752, 255, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1732, 1143, 635, 1, 304, 263, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1898, 1266, 699, 134, 69, 7, 1, 13, 2, 1, 1, 1, 1, 1, 1, 1],
            [1137, 1062, 985, 321, 250, 162, 66, 26, 11, 14, 16, 14, 1, 1, 1, 29],
            [686, 852, 993, 533, 469, 111, 174, 75, 95, 27, 30, 20, 1, 3, 1, 26],
            [180, 956, 919, 544, 448, 246, 215, 132, 141, 107, 36, 39, 23, 35, 17, 58],
            [1, 994, 673, 469, 335, 276, 224, 222, 189, 101, 82, 84, 96, 64, 36, 250],
            [1, 615, 337, 370, 256, 225, 234, 197, 153, 156, 151, 154, 107, 87, 57, 996],
            [4054, 23, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3459, 554, 50, 15, 5, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2835, 1066, 128, 35, 15, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1996, 1693, 261, 86, 31, 10, 8, 3, 1, 1, 1, 1, 1, 1, 1, 1],
            [1209, 1931, 512, 236, 96, 45, 24, 17, 8, 6, 3, 2, 1, 1, 1, 4],
            [1053, 1201, 707, 450, 255, 157, 89, 60, 37, 24, 13, 12, 11, 5, 2, 20],
            [602, 868, 642, 466, 351, 279, 207, 157, 120, 92, 65, 57, 38, 32, 15, 105],
            [293, 438, 378, 350, 276, 266, 213, 220, 205, 157, 139, 124, 119, 123, 1, 794],
            [4029, 1, 49, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3906, 1, 147, 22, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3704, 1, 299, 52, 20, 7, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3103, 1, 681, 176, 69, 33, 14, 6, 5, 1, 2, 1, 1, 1, 1, 1],
            [2263, 1, 1031, 415, 182, 97, 43, 23, 14, 9, 4, 4, 2, 2, 1, 5],
            [1, 1590, 928, 590, 360, 228, 131, 86, 53, 37, 25, 20, 10, 8, 7, 22],
            [1, 964, 751, 532, 433, 343, 249, 195, 149, 100, 80, 56, 52, 36, 29, 126],
            [1, 446, 451, 394, 340, 286, 248, 217, 169, 163, 150, 135, 110, 90, 91, 805],
            [4081, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3623, 434, 20, 7, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3143, 861, 57, 19, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2228, 1602, 192, 48, 12, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1430, 1999, 384, 154, 73, 23, 15, 6, 5, 1, 1, 1, 1, 1, 1, 1],
            [1372, 1242, 661, 363, 184, 104, 52, 38, 24, 21, 13, 5, 5, 4, 1, 7],
            [838, 889, 687, 468, 344, 243, 182, 116, 96, 60, 37, 36, 31, 9, 3, 57],
            [377, 542, 461, 396, 315, 303, 245, 238, 197, 153, 119, 125, 85, 71, 19, 450],
            [4057, 1, 25, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3991, 1, 83, 8, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3854, 1, 192, 33, 3, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3533, 1, 431, 80, 27, 12, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1],
            [2683, 1, 900, 314, 114, 45, 21, 7, 3, 2, 1, 1, 1, 1, 1, 1],
            [1, 1855, 992, 540, 301, 176, 103, 58, 33, 12, 7, 8, 4, 2, 1, 3],
            [1, 1218, 846, 553, 422, 271, 207, 145, 113, 70, 71, 39, 25, 29, 24, 62],
            [1, 697, 531, 400, 396, 290, 275, 188, 138, 152, 148, 98, 91, 89, 82, 520],
        ],
        [
            [4081, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3685, 391, 7, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3504, 560, 19, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2107, 1910, 61, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1045, 2674, 333, 28, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [687, 1818, 1379, 156, 39, 6, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [393, 845, 1251, 911, 477, 148, 51, 8, 4, 2, 1, 1, 1, 1, 1, 1],
            [191, 387, 508, 485, 990, 750, 375, 178, 130, 57, 27, 10, 5, 1, 1, 1],
            [4002, 1, 80, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3961, 1, 120, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3870, 1, 198, 15, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3002, 321, 728, 29, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2279, 1, 1619, 158, 25, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 1194, 1773, 907, 181, 22, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 560, 730, 1405, 1021, 242, 103, 18, 7, 3, 1, 1, 1, 1, 1, 1],
            [1, 262, 352, 520, 931, 758, 675, 321, 156, 75, 34, 6, 2, 1, 1, 1],
            [4081, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3994, 88, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3849, 228, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1912, 2102, 62, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [826, 2920, 298, 36, 4, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [724, 1862, 1126, 313, 37, 22, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1],
            [328, 812, 1059, 977, 511, 282, 75, 18, 26, 2, 1, 1, 1, 1, 1, 1],
            [202, 506, 496, 535, 638, 515, 396, 378, 219, 119, 49, 25, 12, 4, 1, 1],
            [4080, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [4045, 1, 37, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [4051, 1, 31, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3304, 1, 741, 30, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1912, 1, 2053, 84, 28, 7, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 1152, 1878, 797, 202, 37, 14, 7, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 798, 832, 1189, 717, 362, 140, 30, 14, 6, 2, 1, 1, 1, 1, 1],
            [1, 454, 477, 539, 673, 607, 526, 333, 221, 144, 59, 34, 17, 7, 3, 1],
            [2236, 820, 370, 199, 122, 82, 59, 47, 29, 27, 22, 16, 11, 6, 5, 45],
            [1354, 932, 493, 351, 221, 110, 178, 54, 57, 73, 40, 34, 25, 35, 6, 133],
            [972, 713, 741, 234, 286, 310, 91, 149, 146, 94, 35, 89, 12, 69, 7, 148],
            [768, 946, 362, 503, 314, 206, 152, 71, 142, 157, 40, 92, 42, 84, 4, 213],
            [854, 331, 666, 278, 234, 233, 449, 1, 116, 362, 33, 119, 48, 35, 1, 336],
            [1, 1326, 135, 31, 363, 1, 1, 198, 284, 1, 311, 27, 67, 120, 1, 1229],
            [1, 1654, 595, 1, 1, 1, 1, 877, 1, 1, 287, 67, 1, 1, 1, 606],
            [1, 1, 1, 1895, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2187],
            [325, 790, 864, 138, 351, 21, 323, 324, 1, 170, 164, 158, 104, 1, 52, 310],
            [1, 1800, 918, 417, 250, 177, 119, 83, 89, 40, 35, 24, 36, 17, 4, 86],
            [985, 690, 815, 366, 366, 180, 104, 45, 72, 100, 33, 50, 6, 66, 32, 186],
            [624, 753, 687, 605, 358, 47, 313, 130, 135, 101, 9, 43, 1, 33, 42, 215],
            [1, 1615, 705, 108, 314, 328, 48, 222, 140, 1, 1, 76, 1, 103, 1, 432],
            [711, 749, 669, 431, 302, 289, 346, 1, 1, 82, 5, 1, 1, 294, 1, 213],
            [1, 1369, 1, 555, 835, 1, 283, 1, 1, 1, 91, 1, 1, 1, 1, 953],
            [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4081],
            [3956, 110, 13, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 4081, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2229, 1163, 539, 73, 1, 54, 1, 28, 1, 1, 1, 1, 1, 1, 1, 1],
            [2554, 1176, 239, 65, 47, 4, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1],
            [2100, 1220, 366, 185, 138, 43, 17, 1, 8, 1, 3, 4, 1, 1, 3, 5],
            [1417, 1056, 561, 338, 232, 238, 166, 19, 46, 8, 3, 1, 3, 1, 1, 6],
            [1116, 695, 566, 272, 216, 272, 185, 165, 194, 202, 76, 5, 69, 1, 5, 57],
            [1193, 457, 391, 300, 600, 124, 222, 1, 1, 130, 98, 30, 80, 147, 1, 321],
            [1505, 1, 2577, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1556, 680, 1204, 96, 208, 342, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3531, 93, 384, 55, 13, 4, 7, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1575, 1638, 556, 196, 69, 22, 1, 26, 1, 5, 1, 1, 1, 2, 1, 1],
            [402, 1962, 1018, 362, 202, 55, 42, 21, 12, 5, 1, 10, 1, 1, 1, 1],
            [1291, 810, 1069, 409, 227, 63, 62, 46, 32, 1, 46, 2, 17, 1, 6, 14],
            [314, 1126, 877, 903, 150, 269, 120, 53, 49, 79, 1, 21, 1, 45, 14, 74],
            [57, 762, 641, 334, 340, 200, 189, 166, 167, 299, 37, 158, 161, 25, 15, 545],
            [4077, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3849, 213, 16, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3505, 509, 52, 18, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2614, 1307, 116, 36, 8, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1744, 1774, 344, 151, 47, 20, 6, 1, 1, 2, 1, 1, 1, 1, 1, 1],
            [1538, 1207, 635, 346, 184, 75, 33, 35, 17, 8, 6, 4, 3, 1, 1, 3],
            [877, 992, 674, 434, 349, 331, 122, 95, 65, 60, 19, 24, 4, 13, 4, 33],
            [502, 753, 578, 426, 328, 399, 167, 167, 192, 87, 94, 30, 115, 73, 9, 176],
            [4073, 1, 9, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [4005, 1, 76, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3901, 1, 162, 16, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3519, 1, 471, 63, 20, 9, 3, 2, 1, 1, 1, 1, 1, 1, 1, 1],
            [2785, 1, 892, 243, 97, 40, 14, 10, 7, 1, 1, 1, 1, 1, 1, 1],
            [1, 2059, 942, 526, 250, 148, 82, 35, 27, 16, 1, 2, 1, 1, 1, 4],
            [1, 1543, 865, 444, 438, 235, 188, 136, 87, 29, 27, 18, 36, 22, 5, 22],
            [1, 703, 754, 578, 382, 181, 245, 304, 172, 185, 104, 172, 50, 50, 51, 164],
            [4081, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3910, 163, 10, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3634, 401, 45, 2, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2979, 1016, 64, 24, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2086, 1625, 264, 92, 11, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [2128, 1235, 424, 130, 89, 37, 13, 16, 12, 5, 2, 1, 1, 1, 1, 1],
            [1244, 792, 733, 354, 399, 152, 131, 112, 75, 25, 1, 24, 14, 2, 2, 36],
            [469, 677, 427, 398, 564, 291, 307, 187, 80, 114, 39, 1, 136, 121, 81, 204],
            [4078, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [4030, 1, 52, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3948, 1, 121, 13, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3812, 1, 230, 31, 8, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [3345, 1, 556, 90, 61, 25, 1, 9, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 2373, 917, 473, 171, 85, 48, 12, 1, 2, 1, 7, 1, 2, 1, 1],
            [1, 1874, 917, 660, 181, 194, 131, 53, 22, 1, 15, 23, 1, 1, 1, 21],
            [1, 1112, 409, 493, 311, 333, 1, 389, 328, 1, 171, 363, 5, 44, 1, 134],
        ],
    ];

    /// For the mean: a pair for every three steps, for a packet's first tile and for its others.
    const MEAN_SHARES: [[u16; SYMBOLS]; TABLES - MEANS] = [
        [256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256],
        [256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256],
        [20, 95, 82, 29, 57, 118, 212, 453, 1546, 1328, 151, 1, 1, 1, 1, 1],
        [155, 48, 90, 164, 300, 545, 779, 898, 700, 368, 44, 1, 1, 1, 1, 1],
        [21, 164, 29, 50, 119, 218, 400, 1377, 1711, 1, 1, 1, 1, 1, 1, 1],
        [177, 70, 164, 270, 535, 777, 917, 741, 418, 21, 1, 1, 1, 1, 1, 1],
        [154, 57, 67, 127, 236, 485, 1574, 1258, 131, 1, 1, 1, 1, 1, 1, 1],
        [193, 184, 303, 547, 806, 927, 712, 374, 43, 1, 1, 1, 1, 1, 1, 1],
        [227, 49, 107, 227, 430, 1359, 1688, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        [325, 256, 548, 799, 949, 764, 424, 23, 1, 1, 1, 1, 1, 1, 1, 1],
        [256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256],
        [256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256, 256],
    ];

    pub static TRAINED: LazyLock<[Tables; TABLE_SETS]> =
        LazyLock::new(|| SHARES.map(|set| Tables::new(&core::array::from_fn(|i| if i < MEANS { set[i] } else { MEAN_SHARES[i - MEANS] }))));

    /// The chance of a minus, in 4096ths, for each band and the signs to the left and above: 0 none, 1 plus, 3 minus.
    /// Measured on Rawzor. Smooth edges make neighbouring details take turns, or agree, depending on the band.
    const MINUS: [u16; 48] = {
        const PLUS: [[u16; 4]; 3] = [[1207, 2903, 2623, 1673], [2593, 1205, 1243, 1708], [1504, 2107, 1639, 1550]];
        let (mut out, mut i) = ([FULL as u16 / 2; 48], 0);
        while i < 48 {
            let sum = [0, 1, 0, -1][i % 4] + 3 * [0, 1, 0, -1][i / 4 % 4];
            if sum != 0 {
                let plus = PLUS[i / 16][i32::unsigned_abs(sum) as usize - 1];
                out[i] = if sum > 0 { FULL as u16 - plus } else { plus };
            }
            i += 1;
        }
        out
    };

    /// A packet's last signs are plain bits, because the coder starts out too empty to hold less than a bit.
    const PLAIN: u32 = 12;

    /// A row's values that aren't zero, and those that are negative, as bits.
    type Signs = (u64, u64);

    /// Where the chance of a minus for value `i` is, given its row so far and the row above.
    #[inline(always)]
    const fn sign_place(i: u32, now: Signs, above: Signs) -> usize {
        let (left, up) = ((now.0 << 3 >> i & 1) | (now.1 << 3 >> i & 1) << 1, (above.0 >> i & 1) | (above.1 >> i & 1) << 1);
        (16 * (i % 3) as u64 + 4 * up + left) as usize
    }

    struct Writer<'a> {
        state: u32,
        out: &'a mut Vec<u8>,
    }

    impl Writer<'_> {
        #[inline(always)]
        fn make_room(&mut self, limit: u32) {
            while self.state >= limit {
                self.out.push(self.state.to_le_bytes()[0]);
                self.state >>= 8;
            }
        }

        #[inline(always)]
        fn bits(&mut self, mut bits: u64, mut count: u32) {
            while count > 0 {
                self.make_room(LOW << 7);
                let some = count.min(22 - self.state.ilog2());
                count -= some;
                self.state = self.state << some | (bits >> count) as u32 & ((1 << some) - 1);
                bits &= (1 << count) - 1;
            }
        }

        /// Writes whether something with a chance of `chance` 4096ths happened.
        #[inline(always)]
        fn coin(&mut self, happened: bool, chance: u16) {
            let (share, start) = if happened { (chance.into(), 0) } else { (FULL - u32::from(chance), chance.into()) };
            self.make_room(share << 11);
            self.state = self.state / share * FULL + self.state % share + start;
        }

        #[inline(always)]
        fn sizes(&mut self, tile: &Coded, shares: &[Share; SYMBOLS * TABLES]) {
            let mut buffer = [0u8; 256];
            for (codes, sizes) in tile.codes[..tile.len].chunks(48).zip(tile.sizes[..tile.len].chunks(48)).rev() {
                let mut used = 0;
                for (&code, &size) in codes.iter().zip(sizes).rev() {
                    if size >= ESCAPE {
                        self.out.extend_from_slice(&buffer[..used]);
                        used = 0;
                        let rest = size - ESCAPE + 1;
                        let length = rest.ilog2();
                        self.bits(u64::from(rest.reverse_bits() >> (15 - length)) << length, 2 * length + 1);
                    }
                    let share = &shares[usize::from(code)];
                    if self.state >= share.limit << 8 {
                        buffer[used % 256] = self.state.to_le_bytes()[0];
                        used += 1;
                        self.state >>= 8;
                    }
                    buffer[used % 256] = self.state.to_le_bytes()[0];
                    let full = self.state >= share.limit;
                    used += usize::from(full);
                    let next = |state: u32| state + ((u64::from(state) * share.inverse) >> 35) as u32 * u32::from(share.rest);
                    self.state = core::hint::select_unpredictable(full, next(self.state >> 8), next(self.state)) + u32::from(share.start);
                }
                self.out.extend_from_slice(&buffer[..used]);
            }
        }
    }

    /// A packet's first mean is sent whole, the others as differences from the tile before.
    const fn mean_row(step: u8, follows: bool) -> usize {
        MEANS + 2 * (step / 3) as usize + follows as usize
    }

    #[derive(Clone)]
    struct Coded {
        len: usize,
        sizes: [u16; 768],
        codes: [u16; 768],
        /// For the base: bits and how many. For details: which values aren't zero, and which are negative.
        signs: [(u64, u32); 16],
        details: [Signs; 16],
    }

    impl Coded {
        const EMPTY: Self = Self { len: 0, sizes: [0; 768], codes: [0; 768], signs: [(0, 0); 16], details: [(0, 0); 16] };

        #[inline(always)]
        fn detail(&mut self, side: usize, levels: &[i16]) {
            self.len = 3 * side * side;
            let (mut above, mut top) = ([[0u16; 19]; 3], [[0u16; 19]; 3]);
            let mut state = 0u64;
            let outs = self.sizes.chunks_exact_mut(3 * side).zip(self.codes.chunks_exact_mut(3 * side)).zip(&mut self.details);
            for (levels, ((sizes, codes), signs)) in levels.chunks_exact(3 * side).zip(outs) {
                let mut now = [[0u16; 19]; 3];
                let (mut big, mut code) = ([[0u16; 16]; 3], [[0u16; 16]; 3]);
                let (mut odd, mut minus, mut some) = (0u64, 0u64, 0u64);
                for (b, levels) in levels.chunks_exact(side).enumerate() {
                    let mut row = [0i16; 16];
                    row[..side].copy_from_slice(levels);
                    for x in 0..16 {
                        now[b][x + 2] = row[x].unsigned_abs().min(255);
                        big[b][x] = row[x].unsigned_abs().div_ceil(2);
                    }
                    for x in 0..16 {
                        let beside = if b > 0 { now[0][x + 2] } else { 0 } + if b > 1 { now[1][x + 2] } else { 0 };
                        let near = 3 * (now[b][x + 1] + above[b][x + 2]) + above[b][x + 3] + now[b][x] + top[b][x + 2] + beside;
                        let place: u16 = EDGES.iter().map(|&e| u16::from(near >= e as u16)).sum();
                        code[b][x] = (16 * u16::from(b == 2) + place) * 16 + big[b][x].min(ESCAPE);
                    }
                    for x in 0..16 {
                        odd |= u64::from(big[b][x] & 1) << (3 * x + b);
                        minus |= u64::from(row[x] < 0) << (3 * x + b);
                        some |= u64::from(row[x] != 0) << (3 * x + b);
                    }
                }
                (top, above) = (above, now);
                state ^= odd << 1;
                for shift in [2, 4, 8, 16, 32] {
                    state ^= state << shift;
                }
                let (mut all_sizes, mut all_codes) = ([0u16; 48], [0u16; 48]);
                for x in 0..16 {
                    for b in 0..3 {
                        all_sizes[3 * x + b] = big[b][x];
                        all_codes[3 * x + b] = code[b][x];
                    }
                }
                for (i, code) in all_codes.iter_mut().enumerate() {
                    *code += ((state >> i & 1) as u16) << 7;
                }
                sizes.copy_from_slice(&all_sizes[..3 * side]);
                codes.copy_from_slice(&all_codes[..3 * side]);
                state = state >> (3 * side) & 1 | (state >> (3 * side - 1) & 1) << 1;
                *signs = (some, minus);
            }
        }

        fn base(&mut self, levels: &[i16], (row, last): (usize, i16)) {
            self.len = 64;
            let mean = levels[0] - last;
            let (mut near, mut state) = (Near::default(), 0);
            for (i, &level) in levels.iter().enumerate() {
                let level = if i == 0 { mean } else { level };
                let signs = &mut self.signs[i / 8];
                if i % 8 == 0 {
                    *signs = (0, 0);
                }
                let level_size = level.unsigned_abs();
                let size = if i == 0 { level_size.bit_width() as u16 } else { level_size.div_ceil(2) };
                self.sizes[i] = size;
                self.codes[i] = if i == 0 { row } else { near.table(i, state) } as u16 * 16 + size.min(ESCAPE);
                signs.0 |= u64::from(level < 0) << signs.1;
                signs.1 += u32::from(level != 0);
                near.learn(i, level_size);
                state = if i == 0 { 0 } else { follow(state, size) };
            }
            // The mean goes out as its length, and its lower bits after the signs of the first row.
            let (signs, more) = (&mut self.signs[0], u32::from(self.sizes[0].saturating_sub(1)));
            signs.0 |= u64::from(mean.unsigned_abs() & ((1 << more) - 1)) << signs.1;
            signs.1 += more;
        }

        #[inline(always)]
        fn fill(&mut self, layer: Layer, levels: &[i16], mean: (usize, i16)) {
            match layer {
                Layer::Base => self.base(levels, mean),
                Layer::Middle | Layer::Fine => self.detail(layer.side(), levels),
            }
        }
    }

    struct Reader<'a> {
        state: u32,
        bytes: &'a [u8],
        spares: Vec<u16>,
    }

    impl<'a> Reader<'a> {
        const fn new(bytes: &'a [u8]) -> Self {
            let mut new = Self { state: 0, bytes, spares: Vec::new() };
            new.refill();
            new
        }

        #[inline(always)]
        const fn refill(&mut self) {
            while self.state < LOW
                && let Some((&last, rest)) = self.bytes.split_last()
            {
                self.state = self.state << 8 | last as u32;
                self.bytes = rest;
            }
        }

        #[inline(always)]
        fn bits(&mut self, count: u32) -> u64 {
            let (mut out, mut got) = (0, 0);
            while got < count {
                let some = (self.state | 1).ilog2().saturating_sub(14).clamp(1, count - got);
                out |= u64::from(self.state & ((1 << some) - 1)) << got;
                self.state >>= some;
                self.refill();
                got += some;
            }
            out
        }

        #[inline(always)]
        fn coin(&mut self, chance: u16) -> bool {
            let (slot, chance) = (self.state % FULL, u32::from(chance));
            let happened = slot < chance;
            let (share, start) = if happened { (chance, 0) } else { (FULL - chance, chance) };
            self.state = share * (self.state / FULL) + slot - start;
            self.refill();
            happened
        }

        /// Gives a row of details its signs.
        #[inline(always)]
        fn signs(&mut self, out: &mut [i16], above: Signs, more: &mut u32) -> Signs {
            let (side, mut now) = (out.len() / 3, (0, 0));
            for (b, out) in out.chunks_exact(side).enumerate() {
                for (x, &value) in out.iter().enumerate() {
                    now.0 |= u64::from(value != 0) << (3 * x + b);
                }
            }
            let mut left = now.0;
            while left != 0 {
                let i = left.trailing_zeros();
                left &= left - 1;
                let minus = if *more > PLAIN { self.coin(MINUS[sign_place(i, now, above)]) } else { self.bit() };
                *more -= 1;
                if minus {
                    now.1 |= 1 << i;
                    let value = &mut out[(i % 3) as usize * side + (i / 3) as usize];
                    *value = -*value;
                }
            }
            now
        }

        #[inline(always)]
        const fn bit(&mut self) -> bool {
            let bit = self.state & 1 == 1;
            self.state >>= 1;
            self.refill();
            bit
        }

        #[inline(always)]
        fn size(&mut self, starts: &[u16; SYMBOLS]) -> Option<u16> {
            let slot = (self.state % FULL) as u16;
            let symbol = if slot < starts[1] { 0 } else { starts[1..].iter().map(|&s| u16::from(s <= slot)).sum::<u16>() };
            let start = starts[usize::from(symbol)];
            let end = if symbol < ESCAPE { starts[usize::from(symbol) + 1] } else { FULL as u16 };
            self.state = u32::from(end - start) * (self.state / FULL) + u32::from(slot - start);
            self.refill();
            if symbol < ESCAPE {
                return Some(symbol);
            }
            let length = (0..=LONGEST).find(|_| self.bit())?;
            Some((0..length).fold(1, |v, _| v << 1 | u16::from(self.bit())) - 1 + ESCAPE)
        }

        #[inline(always)]
        fn detail<const SIDE: usize>(&mut self, tables: &Tables, out: &mut [i16]) -> Option<()> {
            let (mut above, mut top) = ([[0u16; 20]; 3], [[0u16; 20]; 3]);
            let mut state = 0u8;
            for out in out.chunks_exact_mut(3 * SIDE) {
                let mut known = [[0u16; SIDE]; 3];
                for b in 0..3 {
                    for x in 0..SIDE {
                        known[b][x] = 3 * above[b][x + 2] + above[b][x + 3] + top[b][x + 2];
                    }
                }
                let mut now = [[0u16; 20]; 3];
                let mut recent = 0u64;
                for x in 0..SIDE {
                    let mut same = 0;
                    for b in 0..3 {
                        let near = known[b][x] + 3 * (recent >> 16 & 255) as u16 + (recent >> 40 & 255) as u16 + same;
                        let ruler = u16::from(state >> 1);
                        let size = self.size(&tables.starts[16 * usize::from(b == 2) + usize::from(ruler) * CONTEXTS + usize::from(PLACE[usize::from(near.min(63))] % 8)])?;
                        let level = (2 * size).saturating_sub(ruler);
                        state = follow(state, size);
                        out[b * SIDE + x] = level.cast_signed();
                        let small = level.min(255);
                        now[b][x + 2] = small;
                        recent = recent << 8 | u64::from(small);
                        same += small;
                    }
                }
                (top, above) = (above, now);
            }
            Some(())
        }

        fn base(&mut self, (tables, row): (&Tables, usize), out: &mut [i16]) -> Option<()> {
            let (mut near, mut state) = (Near::default(), 0);
            for (i, out) in out.iter_mut().enumerate() {
                let size = self.size(&tables.starts[if i == 0 { row } else { near.table(i, state) }])?;
                let level = if i == 0 { size } else { (2 * size).saturating_sub((state >> 1).into()) };
                state = if i == 0 { 0 } else { follow(state, size) };
                near.learn(i, level);
                *out = level.cast_signed();
            }
            (out[0] < 14).then_some(())
        }

        #[inline(always)]
        fn layer(&mut self, (layer, step): (Layer, u8), out: &mut [i16]) -> Option<()> {
            let tables = &TRAINED[self.bits(TABLE_SETS.ilog2()) as usize];
            let spare = layer == Layer::Base && self.bits(1) == 1;
            for (i, out) in out.chunks_exact_mut(layer.span().len()).enumerate() {
                match layer {
                    Layer::Base => self.base((tables, mean_row(step, i > 0)), out),
                    Layer::Middle => self.detail::<8>(tables, out),
                    Layer::Fine => self.detail::<16>(tables, out),
                }?;
            }
            if layer != Layer::Base {
                let mut more = out.iter().map(|&v| u32::from(v != 0)).sum();
                for out in out.chunks_exact_mut(layer.span().len()) {
                    out.chunks_exact_mut(3 * layer.side()).fold((0, 0), |above, out| self.signs(out, above, &mut more));
                }
                return (self.state == 1 && self.bytes.is_empty()).then_some(());
            }
            for (row, out) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let more = if row % 8 == 0 { (out[0] - 1).max(0).cast_unsigned().into() } else { 0 };
                let mut signs = self.bits(out.iter().map(|&v| u32::from(v != 0)).sum::<u32>() + more);
                for value in &mut *out {
                    let some = u8::from(*value != 0);
                    let minus = i16::from(some & signs.to_le_bytes()[0]);
                    *value = (*value ^ -minus) + minus;
                    signs >>= some;
                }
                if spare && row % 8 == 7 {
                    let spare = self.bits(SPARE_BITS) as u16;
                    self.spares.push(spare);
                }
                if more > 0 {
                    let size = 1 << more | signs as i16;
                    out[0] = if out[0] < 0 { -size } else { size };
                }
            }
            let mut last = 0;
            for tile in out.as_chunks_mut::<64>().0 {
                tile[0] += last;
                last = tile[0];
                if last.unsigned_abs() >= 1 << 13 {
                    return None;
                }
            }
            (self.state == 1 && self.bytes.is_empty()).then_some(())
        }

    }

    /// Dependent quantisation with four states (Schwarz et al. 2019): states 2 and 3 use odd levels.
    const fn follow(state: u8, size: u16) -> u8 {
        state >> 1 | (state << 1 ^ (size as u8) << 1) & 2
    }

    /// Sizes around a place in the base layer. Its 64 values are the mean and three bands at each of three scales,
    /// laid out as a square with the mean in the top left corner.
    #[derive(Clone, Default)]
    struct Near([[u16; 11]; 10]);

    impl Near {
        #[inline(always)]
        fn table(&self, i: usize, state: u8) -> usize {
            let (x, y, sizes) = (i % 8, i / 8, &self.0);
            let side = 1 << x.max(y).ilog2();
            let kind = 2 + 2 * usize::from(side > 1) + usize::from(x & y & side > 0);
            let (beside, parent) = (sizes[y + 2][x + 1] + sizes[y + 1][x + 2], sizes[y / 2 + 2][x / 2 + 2]);
            let near = 3 * beside + sizes[y + 1][x + 3] + sizes[y + 2][x] + sizes[y][x + 2] + 2 * parent;
            (2 * kind + usize::from(state >> 1)) * CONTEXTS + usize::from(BASE_PLACE[usize::from(near.min(255))])
        }

        #[inline(always)]
        fn learn(&mut self, i: usize, level: u16) {
            self.0[i / 8 + 2][i % 8 + 2] = if i == 0 { 0 } else { level.min(255) };
        }
    }

    /// The 9/7 wavelet in lifting steps (Daubechies and Sweldens 1998).
    const LIFTS: [f32; 4] = [-1.586_134_3, -0.052_980_12, 0.882_911_1, 0.443_506_85];
    const GAIN: f32 = 1.149_604_4;
    const SCALES: usize = 5;
    const WIDE: usize = 16;

    /// Splits `N` lines into coarse and fine parts, or puts them back together. Takes their even and odd values.
    #[inline(always)]
    fn lift<const N: usize>(even: &mut [[f32; N]], odd: &mut [[f32; N]], back: bool) {
        let scale = |line: &mut [[f32; N]], by: f32| line.as_flattened_mut().iter_mut().for_each(|v| *v *= by);
        let add = |to: &mut [f32; N], [a, b]: [&[f32; N]; 2], factor: f32| {
            for x in 0..N {
                to[x] += factor * (a[x] + b[x]);
            }
        };
        let end = even.len() - 1;
        if back {
            scale(even, 1.0 / GAIN);
            scale(odd, GAIN);
        }
        for i in 0..4 {
            let (step, factor) = if back { (3 - i, -LIFTS[3 - i]) } else { (i, LIFTS[i]) };
            if step % 2 == 0 {
                odd.iter_mut().zip(even.array_windows()).for_each(|(to, [a, b])| add(to, [a, b], factor));
                add(&mut odd[end], [&even[end]; 2], factor);
            } else {
                add(&mut even[0], [&odd[0]; 2], factor);
                even[1..].iter_mut().zip(odd.array_windows()).for_each(|(to, [a, b])| add(to, [a, b], factor));
            }
        }
        if !back {
            scale(even, GAIN);
            scale(odd, 1.0 / GAIN);
        }
    }

    /// The wavelet coefficients of a whole picture, or its pixels, with sides that are multiples of `TILE`.
    struct Plane {
        across: usize,
        down: usize,
        data: Vec<f32>,
    }

    impl Plane {
        #[inline(always)]
        fn wavelet(&mut self, back: bool) {
            let stride = TILE * self.across;
            let mut room = vec![[0.0; WIDE]; TILE * self.across.max(self.down)];
            for i in 0..SCALES {
                let scale = if back { SCALES - 1 - i } else { i };
                let (wide, half) = (stride >> scale, (TILE * self.down) >> (scale + 1));
                for upright in [!back, back] {
                    if upright {
                        let (even, odd) = room[..2 * half].split_at_mut(half);
                        for first in (0..wide).step_by(WIDE) {
                            let lanes = WIDE.min(wide - first);
                            let places = |row: usize, split: bool| if split { [row, row + half] } else { [2 * row, 2 * row + 1] }.map(|y| y * stride + first);
                            for (row, (even, odd)) in even.iter_mut().zip(&mut *odd).enumerate() {
                                let [a, b] = places(row, back);
                                even[..lanes].copy_from_slice(&self.data[a..][..lanes]);
                                odd[..lanes].copy_from_slice(&self.data[b..][..lanes]);
                            }
                            lift(even, odd, back);
                            for (row, (even, odd)) in even.iter().zip(&*odd).enumerate() {
                                let [a, b] = places(row, !back);
                                self.data[a..][..lanes].copy_from_slice(&even[..lanes]);
                                self.data[b..][..lanes].copy_from_slice(&odd[..lanes]);
                            }
                        }
                        continue;
                    }
                    let (even, odd) = room.as_flattened_mut().as_chunks_mut::<1>().0[..wide].split_at_mut(wide / 2);
                    for row in self.data.chunks_exact_mut(stride).take(2 * half) {
                        let row = &mut row[..wide];
                        if back {
                            even.as_flattened_mut().copy_from_slice(&row[..wide / 2]);
                            odd.as_flattened_mut().copy_from_slice(&row[wide / 2..]);
                        } else {
                            row.as_chunks::<2>().0.iter().zip(even.iter_mut().zip(&mut *odd)).for_each(|(&[a, b], (even, odd))| (*even, *odd) = ([a], [b]));
                        }
                        lift(even, odd, back);
                        if back {
                            row.as_chunks_mut::<2>().0.iter_mut().zip(even.iter().zip(&*odd)).for_each(|(to, ([a], [b]))| *to = [*a, *b]);
                        } else {
                            row[..wide / 2].copy_from_slice(even.as_flattened());
                            row[wide / 2..].copy_from_slice(odd.as_flattened());
                        }
                    }
                }
            }
        }

        /// Where the values of a tile are: runs of equal length in the tile and in the plane.
        #[inline(always)]
        fn runs(&self, tile: usize, mut each: impl FnMut(usize, usize, usize)) {
            let (x, y, stride) = (tile % self.across, tile / self.across, TILE * self.across);
            each(0, y * stride + x, 1);
            for scale in 0..SCALES {
                let side = 1 << scale;
                for (band, [right, low]) in [[1, 0], [0, 1], [1, 1]].into_iter().enumerate() {
                    for row in 0..side {
                        let inside = if side < 8 { 8 * (low * side + row) + right * side } else { side * side + (3 * row + band) * side };
                        let (top, left) = (low * side * self.down + side * y + row, right * side * self.across + side * x);
                        each(inside, top * stride + left, side);
                    }
                }
            }
        }
    }

    /// A base can also carry a rough mean and two slopes of a tile far away, in case that one gets lost.
    /// The first bit of a base packet says whether it does.
    const SPARE: [(usize, f32, i32); 3] = [(0, 512.0, 4), (1, 512.0, 3), (8, 512.0, 3)];
    pub(crate) const SPARE_BITS: u32 = 10;

    #[derive(Clone)]
    pub struct Picture {
        width: usize,
        height: usize,
        across: usize,
        levels: Vec<Levels>,
        steps: Vec<[Option<u8>; 3]>,
        spares: Vec<Option<u16>>,
        work: Vec<i16>,
        fast: bool,
        pub patch: bool,
    }

    impl Picture {
        #[must_use]
        pub fn blank(width: usize, height: usize) -> Option<Self> {
            let fast = is_x86_feature_detected!("avx512f")
                && is_x86_feature_detected!("avx512vl")
                && is_x86_feature_detected!("avx512bw")
                && is_x86_feature_detected!("avx512vbmi")
                && is_x86_feature_detected!("avx512vnni")
                && is_x86_feature_detected!("bmi1")
                && is_x86_feature_detected!("bmi2")
                && is_x86_feature_detected!("lzcnt")
                && is_x86_feature_detected!("popcnt");
            Some(Self { fast, ..Self::portable(width, height)? })
        }

        #[must_use]
        pub fn portable(width: usize, height: usize) -> Option<Self> {
            let pixels = width.checked_mul(height)?;
            if pixels == 0 || pixels > crate::image::MAX_PIXELS || width.max(height) > 1 << 16 {
                return None;
            }
            let across = width.div_ceil(TILE);
            let tiles = across * height.div_ceil(TILE);
            let (levels, steps) = (vec![[0; TILE * TILE]; tiles], vec![[None; 3]; tiles]);
            Some(Self { width, height, across, levels, steps, spares: vec![None; tiles], work: Vec::new(), fast: false, patch: true })
        }

        #[must_use]
        pub const fn tiles(&self) -> usize {
            self.levels.len()
        }

        /// Drops what was received of one layer of one tile.
        pub fn forget(&mut self, layer: Layer, tile: usize) {
            self.steps[tile][layer as usize] = None;
            if layer == Layer::Base {
                let other = self.partner(tile);
                self.spares[other] = None;
            }
        }

        /// The tile whose spare travels with `tile`: far away, and never in the same packet if packets hold up to 4 tiles.
        #[must_use]
        pub const fn partner(&self, tile: usize) -> usize {
            (tile + 5 * self.tiles() / 8 + 1) % self.tiles()
        }

        /// Tiles in one row.
        #[must_use]
        pub const fn across(&self) -> usize {
            self.across
        }

        #[must_use]
        pub fn has(&self, layer: Layer, tile: usize) -> bool {
            self.steps.get(tile).is_some_and(|steps| steps[layer as usize].is_some())
        }

        #[must_use]
        pub fn unpack(&mut self, packet: &Packet<'_>, bytes: &[u8]) -> Option<()> {
            if packet.step >= STEPS || packet.tiles.iter().any(|&t| t >= self.tiles()) {
                return None;
            }
            let (span, layer) = (packet.layer.span(), packet.layer);
            self.work.clear();
            self.work.resize(packet.tiles.len() * span.len(), 0);
            let mut reader = Reader::new(bytes);
            reader.layer((layer, packet.step), &mut self.work)?;
            for (work, &tile) in self.work.chunks_exact(span.len()).zip(packet.tiles) {
                self.levels[tile][span.clone()].copy_from_slice(work);
                self.steps[tile][layer as usize] = Some(packet.step);
            }
            for (&spare, &tile) in reader.spares.iter().zip(packet.tiles) {
                let other = self.partner(tile);
                self.spares[other] = Some(spare);
            }
            Some(())
        }

        /// Gives tiles without a base the mean of the tiles around them, working inwards.
        fn patch_holes(&self, plane: &mut Plane) {
            let mut known: Vec<bool> = (0..self.tiles()).map(|tile| self.has(Layer::Base, tile)).collect();
            for tile in (0..known.len()).filter(|&t| !self.has(Layer::Base, t)) {
                if let Some(spare) = self.spares[tile] {
                    let values = open_spare(spare);
                    let mut spots = [0; 3];
                    plane.runs(tile, |inside, at, _| {
                        for (spot, value) in spots.iter_mut().zip(&values) {
                            if value.0 == inside {
                                *spot = at;
                            }
                        }
                    });
                    for (spot, value) in spots.into_iter().zip(values) {
                        plane.data[spot] = value.1;
                    }
                    known[tile] = true;
                }
            }
            loop {
                let before = known.clone();
                let mean = |tile: usize| tile / self.across * TILE * self.across + tile % self.across;
                for tile in (0..known.len()).filter(|&t| !before[t]) {
                    let x = tile % self.across;
                    let beside = [(x > 0).then(|| tile - 1), (x + 1 < self.across).then_some(tile + 1), tile.checked_sub(self.across), Some(tile + self.across)];
                    let (mut sum, mut count) = (0.0, 0.0);
                    for near in beside.into_iter().flatten().filter(|&t| before.get(t) == Some(&true)) {
                        (sum, count) = (sum + plane.data[mean(near)], count + 1.0);
                    }
                    if count > 0.0 {
                        (plane.data[mean(tile)], known[tile]) = (sum / count, true);
                    }
                }
                if known == before {
                    return;
                }
            }
        }

        #[inline(always)]
        fn draw(&self, pixels: &mut [u8]) {
            let mut plane = Plane { across: self.across, down: self.tiles() / self.across, data: vec![0.0; TILE * TILE * self.tiles()] };
            for (tile, (levels, steps)) in self.levels.iter().zip(&self.steps).enumerate() {
                let mut spots = [(0, 0, 0); 94];
                let mut count = 0;
                plane.runs(tile, |inside, at, length| {
                    spots[count] = (inside, at, length);
                    count += 1;
                });
                let scales = Layer::ALL.map(|layer| steps[layer as usize].map_or(0.0, |s| 0.5 * step_size(s)));
                // The mean has no second quantiser, so its levels are whole steps.
                plane.data[spots[0].1] = 2.0 * f32::from(levels[0]) * scales[0];
                for (inside, at, length) in spots.into_iter().skip(1) {
                    let scale = scales[usize::from(inside >= 64) + usize::from(inside >= 256)];
                    for (out, &level) in plane.data[at..][..length].iter_mut().zip(&levels[inside..][..length]) {
                        *out = f32::from(level) * scale;
                    }
                }
            }
            if self.patch {
                self.patch_holes(&mut plane);
            }
            plane.wavelet(true);
            for (out, row) in pixels.chunks_exact_mut(self.width).zip(plane.data.chunks_exact(TILE * self.across)) {
                out.iter_mut().zip(row).for_each(|(out, &value)| *out = to_pixel(value + 128.0));
            }
        }

        #[must_use]
        pub fn image(&self) -> Option<Image> {
            let mut pixels = vec![0; self.width * self.height];
            self.draw(&mut pixels);
            Image::new(self.width, self.height, pixels)
        }
    }

    #[inline(always)]
    fn transform_all(image: &Image, across: usize, out: &mut [[f32; TILE * TILE]]) {
        let (width, height) = (image.width(), image.height());
        let mut plane = Plane { across, down: out.len() / across, data: Vec::with_capacity(TILE * TILE * out.len()) };
        for y in 0..TILE * plane.down {
            let row = &image.pixels()[y.min(height - 1) * width..][..width];
            plane.data.extend(row.iter().map(|&v| f32::from(v) - 128.0));
            plane.data.resize((y + 1) * TILE * across, f32::from(row[width - 1]) - 128.0);
        }
        plane.wavelet(false);
        for (tile, out) in out.iter_mut().enumerate() {
            plane.runs(tile, |inside, at, length| out[inside..][..length].copy_from_slice(&plane.data[at..][..length]));
        }
    }

    #[derive(Clone)]
    struct Work {
        targets: [[i32; 768]; 4],
        steps: [[[u32; 4]; 48]; 4],
        last: [[[u32; 4]; 51]; 4],
        above: [[[u32; 4]; 48]; 4],
        kept: [[[[u8; 4]; 48]; 16]; 4],
        starts: [[[u32; 4]; 16]; 4],
        coded: Vec<Coded>,
    }

    #[derive(Clone)]
    pub struct Sender {
        wanted: Vec<[f32; TILE * TILE]>,
        picture: Picture,
        /// Whether base layers carry spares.
        pub spare: bool,
        /// What was sent with each set of tables, for learning them.
        pub counts: Option<Vec<Counts>>,
        work: Box<Work>,
    }

    impl Sender {
        #[must_use]
        pub fn new(image: &Image) -> Option<Self> {
            Self::build(image, Picture::blank(image.width(), image.height())?)
        }

        #[must_use]
        pub fn portable(image: &Image) -> Option<Self> {
            Self::build(image, Picture::portable(image.width(), image.height())?)
        }

        #[expect(clippy::unnecessary_wraps, reason = "keeps both constructors short")]
        fn build(image: &Image, picture: Picture) -> Option<Self> {
            let mut wanted = vec![[0.0; TILE * TILE]; picture.tiles()];
            transform_all(image, picture.across, &mut wanted);
            let work = Work {
                targets: [[0; 768]; 4],
                steps: [[[0; 4]; 48]; 4],
                last: [[[0; 4]; 51]; 4],
                above: [[[0; 4]; 48]; 4],
                kept: [[[[0; 4]; 48]; 16]; 4],
                starts: [[[0; 4]; 16]; 4],
                coded: vec![Coded::EMPTY],
            };
            Some(Self { wanted, picture, spare: false, counts: None, work: Box::new(work) })
        }

        #[must_use]
        pub const fn picture(&self) -> &Picture {
            &self.picture
        }

        #[inline(always)]
        fn quantise(&mut self, packet: &Packet<'_>, set: usize) {
            let (step, span) = (step_size(packet.step), packet.layer.span());
            for &tile in packet.tiles {
                self.picture.steps[tile][packet.layer as usize] = Some(packet.step);
                if packet.layer == Layer::Base {
                    let (levels, wanted) = (&mut self.picture.levels[tile][..64], &self.wanted[tile]);
                    trellis_base(&core::array::from_fn(|i| nearest(wanted[i] * 64.0 / step)), &TRAINED[set], levels);
                    levels[0] = nearest(wanted[0] / step) as i16;
                    let other = self.picture.partner(tile);
                    self.picture.spares[other] = self.spare.then(|| pack_spare(&self.wanted[other]));
                }
            }
            let mut left = if packet.layer == Layer::Base { &[] } else { packet.tiles };
            while !left.is_empty() {
                let count = if left.len() >= 4 { 4 } else { left.len().min(2) };
                let (some, rest) = left.split_at(count);
                left = rest;
                for (targets, &tile) in self.work.targets.iter_mut().zip(some) {
                    for (out, value) in targets.iter_mut().zip(&self.wanted[tile][span.clone()]) {
                        *out = nearest(value * 64.0 / step);
                    }
                }
                self.search((packet.layer, &TRAINED[set]), some);
            }
        }

        fn search(&mut self, (layer, tables): (Layer, &Tables), tiles: &[usize]) {
            let (side, span) = (layer.side(), layer.span());
            let near = self.work.targets[..tiles.len()].iter().all(|t| t[..span.len()].iter().all(|v| v.unsigned_abs() < FAR - 192));
            if self.picture.fast && near {
                // SAFETY: `fast` is only set when the CPU has every feature named on `trellis_wide`.
                unsafe {
                    match (tiles.len(), side) {
                        (1, 8) => trellis_wide::<1, 8>(tables, &mut self.work),
                        (2, 8) => trellis_wide::<2, 8>(tables, &mut self.work),
                        (_, 8) => trellis_wide::<4, 8>(tables, &mut self.work),
                        (1, _) => trellis_wide::<1, 16>(tables, &mut self.work),
                        (2, _) => trellis_wide::<2, 16>(tables, &mut self.work),
                        _ => trellis_wide::<4, 16>(tables, &mut self.work),
                    }
                }
                for (slot, &tile) in tiles.iter().enumerate() {
                    let ends = self.work.steps[slot][0];
                    let mut at = (0..4).min_by_key(|&e| ends[e] >> 12).unwrap_or(0);
                    let out = &mut self.picture.levels[tile][span.clone()];
                    for y in (0..side).rev() {
                        let (kept, out) = (&self.work.kept[slot][y], &mut out[3 * side * y..][..3 * side]);
                        let target = &self.work.targets[slot][3 * side * y..][..3 * side];
                        for b in 0..3 {
                            for x in 0..side {
                                let level = i16::from(kept[3 * x + b][at]);
                                out[b * side + x] = if target[b * side + x] < 0 { -level } else { level };
                            }
                        }
                        at = (self.work.starts[slot][y][at] & 3) as usize;
                    }
                }
            } else {
                for (slot, &tile) in tiles.iter().enumerate() {
                    trellis(&self.work.targets[slot][..span.len()], tables, &mut self.picture.levels[tile][span.clone()]);
                }
            }
        }

        /// Gives each value its table, and says what the packet costs with each set of tables.
        #[inline(always)]
        fn price(&mut self, packet: &Packet<'_>) -> [u64; TABLE_SETS] {
            let (mut last, mut costs) = (None, [0u64; TABLE_SETS]);
            for (&tile, coded) in packet.tiles.iter().zip(&mut self.work.coded) {
                let levels = &self.picture.levels[tile];
                coded.fill(packet.layer, &levels[packet.layer.span()], (mean_row(packet.step, last.is_some()), last.unwrap_or(0)));
                last = Some(levels[0]);
                for (cost, tables) in costs.iter_mut().zip(&*TRAINED) {
                    let prices = tables.prices.as_flattened();
                    *cost += coded.codes[..coded.len].iter().map(|&code| u64::from(prices[usize::from(code)])).sum::<u64>();
                }
            }
            costs
        }

        #[inline(always)]
        fn send(&mut self, packet: &Packet<'_>, out: &mut Vec<u8>) {
            if self.work.coded.len() < packet.tiles.len() {
                self.work.coded.resize(packet.tiles.len(), Coded::EMPTY);
            }
            let (step, span, rare) = (step_size(packet.step), packet.layer.span(), if packet.layer == Layer::Base { 6 } else { 44 });
            let big: usize = packet.tiles.iter().map(|&tile| self.wanted[tile][span.clone()].iter().filter(|v| v.abs() > step).count()).sum();
            let mut set = usize::from(rare * big < span.len() * packet.tiles.len());
            self.quantise(packet, set);
            let costs = self.price(packet);
            // The guess is right five times in six, and a near miss isn't worth a second search.
            if costs[1 - set] < costs[set] - costs[set] / 64 {
                set = 1 - set;
                self.quantise(packet, set);
                self.price(packet);
            }
            if let Some(counts) = &mut self.counts {
                for &code in self.work.coded[..packet.tiles.len()].iter().flat_map(|coded| &coded.codes[..coded.len]) {
                    counts[set][usize::from(code) / SYMBOLS][usize::from(code) % SYMBOLS] += 1;
                }
            }
            let mut writer = Writer { state: 1, out };
            let coded = &mut self.work.coded;
            let mut plain = PLAIN;
            for (&tile, coded) in packet.tiles.iter().zip(&mut *coded).rev() {
                if let (Layer::Base, Some(spare)) = (packet.layer, self.picture.spares[self.picture.partner(tile)]) {
                    writer.bits(spare.into(), SPARE_BITS);
                }
                for row in (0..packet.layer.side()).rev() {
                    if packet.layer == Layer::Base {
                        writer.bits(coded.signs[row].0, coded.signs[row].1);
                        continue;
                    }
                    let (now, above) = (coded.details[row], if row > 0 { coded.details[row - 1] } else { (0, 0) });
                    let mut left = now.0;
                    while left != 0 {
                        let i = left.ilog2();
                        left ^= 1 << i;
                        if plain > 0 {
                            plain -= 1;
                            writer.bits(now.1 >> i & 1, 1);
                        } else {
                            writer.coin(now.1 >> i & 1 == 1, MINUS[sign_place(i, now, above)]);
                        }
                    }
                }
            }
            let shares = TRAINED[set].shares.as_flattened().first_chunk().unwrap();
            for coded in coded[..packet.tiles.len()].iter().rev() {
                writer.sizes(coded, shares);
            }
            if packet.layer == Layer::Base {
                writer.bits(self.spare.into(), 1);
            }
            writer.bits(set as u64, TABLE_SETS.ilog2());
            writer.make_room(1);
        }

        #[target_feature(enable = "avx512f,avx512vl,avx512bw,bmi1,bmi2,lzcnt,popcnt")]
        fn send_fast(&mut self, packet: &Packet<'_>, out: &mut Vec<u8>) {
            self.send(packet, out);
        }

        #[must_use]
        pub fn pack(&mut self, packet: &Packet<'_>, out: &mut Vec<u8>) -> Option<()> {
            if packet.step >= STEPS || packet.tiles.iter().any(|&t| t >= self.picture.tiles()) {
                return None;
            }
            if self.picture.fast {
                // SAFETY: `fast` is only set when the CPU has every feature named on `send_fast`.
                unsafe { self.send_fast(packet, out) };
            } else {
                self.send(packet, out);
            }
            Some(())
        }

}

    fn pack_spare(wanted: &[f32]) -> u16 {
        SPARE.iter().fold(0, |sum, &(at, step, bits)| {
            let half = 1 << (bits - 1);
            sum << bits | (nearest(wanted[at] / step).clamp(-half, half - 1) + half).cast_unsigned() as u16
        })
    }

    fn open_spare(mut spare: u16) -> [(usize, f32); 3] {
        let mut out = SPARE.map(|(at, step, bits)| (at, step, bits));
        for (_, step, bits) in out.iter_mut().rev() {
            *step *= f32::from(spare & ((1 << *bits) - 1)) - f32::from(1u8 << (*bits - 1));
            spare >>= *bits;
        }
        out.map(|(at, value, _)| (at, value))
    }

    #[inline(always)]
    const fn nearest(value: f32) -> i32 {
        const SHIFT: f32 = 12_582_912.0;
        (value + SHIFT).to_bits().cast_signed() - SHIFT.to_bits().cast_signed()
    }

    #[inline(always)]
    const fn to_pixel(value: f32) -> u8 {
        const SHIFT: f32 = 8_388_608.0;
        let value = (value + 0.5).max(0.0).min(255.0);
        let near = value + SHIFT;
        (near.to_bits() - (near - SHIFT > value) as u32) as u8
    }

    /// The best levels for the base layer, whose 64 values are too tangled for SIMD. Leaves the mean alone.
    fn trellis_base(target: &[i32; 64], tables: &Tables, out: &mut [i16]) {
        let (mut paths, mut steps) = ([const { (1u64 << 50, Near([[0; 11]; 10])) }; 4], [[(0, 0); 4]; 64]);
        paths[0].0 = 0;
        for (i, &target) in target.iter().enumerate().skip(1) {
            let mut best = [(u64::MAX, 0, 0); 4];
            for (from, (cost, near)) in (0..4).zip(&paths) {
                let prices = &tables.prices[near.table(i, from)];
                for odd in 0..2 {
                    let (more, level) = weigh(target.unsigned_abs(), ((from >> 1).into(), odd.into()), prices);
                    let (cost, best) = (cost.saturating_add(more), &mut best[usize::from(follow(from, odd))]);
                    if cost < best.0 {
                        *best = (cost, from, level);
                    }
                }
            }
            steps[i] = best.map(|(_, from, level)| (from, level));
            paths = best.map(|(cost, from, level)| {
                let mut near = paths[usize::from(from)].1.clone();
                near.learn(i, level);
                (cost, near)
            });
        }
        let mut at = (0..4).min_by_key(|&at| paths[at].0).unwrap_or(0);
        for i in (1..64).rev() {
            let (from, level) = steps[i][at];
            out[i] = if target[i] < 0 { -level.cast_signed() } else { level.cast_signed() };
            at = usize::from(from);
        }
    }

    #[derive(Clone, Copy)]
    struct Path {
        cost: u64,
        recent: u64,
        origin: u8,
    }

    fn trellis(target: &[i32], tables: &Tables, out: &mut [i16]) {
        let mut paths = [Path { cost: 1 << 50, recent: 0, origin: 0 }; 4];
        let mut steps = [[(0u8, 0u16); 4]; 768];
        let (mut rows, mut above) = ([[0u16; 51]; 4], [[0u16; 48]; 4]);
        let side = if target.len() == 192 { 8 } else { 16 };
        paths[0].cost = 0;
        for (y, target) in target.chunks_exact(3 * side).enumerate() {
            let steps = &mut steps[3 * side * y..][..3 * side];
            for (from, path) in paths.iter_mut().enumerate() {
                *path = Path { recent: 0, origin: from as u8, ..*path };
            }
            for (x, step) in steps.iter_mut().enumerate() {
                let target = target[x % 3 * side + x / 3].unsigned_abs();
                let mut far = None;
                let row = tables.row((target, usize::from(x % 3 == 2)), &mut far);
                let old = paths;
                let place = old.map(|path| {
                    let last = path.recent.to_le_bytes().map(u16::from);
                    let same = [0, last[0], last[0] + last[1]][x % 3];
                    PLACE[usize::from((above[usize::from(path.origin)][x] + 3 * last[2] + last[5] + same).min(63))]
                });
                for (to, (path, step)) in paths.iter_mut().zip(step).enumerate() {
                    let key = |from: usize| {
                        let odd = usize::from(to >> 1 != from & 1);
                        let price = row.0[16 * odd + 8 * (from >> 1) + usize::from(place[from])];
                        ((old[from].cost + u64::from(price >> 12)) << 2 | from as u64, (price >> 2 & 1023) as u16)
                    };
                    let (first, second) = (key(2 * (to & 1)), key(2 * (to & 1) + 1));
                    let (key, level) = if second.0 < first.0 { second } else { first };
                    let from = (key & 3) as usize;
                    *path = Path { cost: key >> 2, recent: old[from].recent << 8 | u64::from(level.min(255)), origin: old[from].origin };
                    *step = (from as u8, level);
                }
            }
            let old = rows;
            for (end, (now, above)) in rows.iter_mut().zip(&mut above).enumerate() {
                let mut at = end;
                for (now, step) in now.iter_mut().zip(&*steps).rev() {
                    *now = step[at].1.min(255);
                    at = usize::from(step[at].0);
                }
                for x in 0..3 * side {
                    above[x] = 3 * now[x] + now[x + 3] + old[at][x];
                }
            }
        }
        let mut at = (0..4).min_by_key(|&s| paths[s].cost).unwrap_or(0);
        for (i, step) in steps[..target.len()].iter().enumerate().rev() {
            let i = i / (3 * side) * 3 * side + i % 3 * side + i % (3 * side) / 3;
            let (from, level) = step[at];
            out[i] = if target[i] < 0 { -level.cast_signed() } else { level.cast_signed() };
            at = usize::from(from);
        }
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    fn load(from: &[u32; 4]) -> __m128i {
        // SAFETY: `from` is 16 readable bytes and the load needs no alignment.
        unsafe { _mm_loadu_si128(from.as_ptr().cast()) }
    }

    #[inline]
    #[target_feature(enable = "sse2")]
    fn store(to: &mut [u32; 4], value: __m128i) {
        // SAFETY: `to` is 16 writable bytes and the store needs no alignment.
        unsafe { _mm_storeu_si128(to.as_mut_ptr().cast(), value) }
    }

    #[inline]
    #[target_feature(enable = "avx512f")]
    fn load_half(from: &[u32; 16]) -> __m512i {
        // SAFETY: `from` is 64 readable bytes and the load needs no alignment.
        unsafe { _mm512_loadu_si512(from.as_ptr().cast()) }
    }

    #[inline]
    #[target_feature(enable = "avx")]
    fn pick(from: __m128i, which: __m128i) -> __m128i {
        _mm_castps_si128(_mm_permutevar_ps(_mm_castsi128_ps(from), which))
    }

    #[target_feature(enable = "avx512f,avx512vl,avx512bw,avx512vbmi,avx512vnni,bmi1,bmi2,lzcnt,popcnt")]
    fn trellis_wide<const N: usize, const SIDE: usize>(tables: &Tables, work: &mut Work) {
        // SAFETY: `PLACE` is 64 readable bytes and the load needs no alignment.
        let place = unsafe { _mm512_loadu_si512(PLACE.as_ptr().cast()) };
        let spread = _mm256_setr_epi32(0, 2, 0, 2, 1, 3, 1, 3);
        let section = _mm256_setr_epi32(0, 8, 16, 24, 16, 24, 0, 8);
        let from = _mm256_slli_epi32::<10>(spread);
        let (zero, byte, origin) = (_mm_setzero_si128(), _mm_set1_epi32(255), _mm_setr_epi32(0, 1, 2, 3));
        let weights = [_mm_set1_epi32(0x0300), _mm_set1_epi32(0x0301), _mm_set1_epi32(0x0300)];
        let never = (NEVER << 12).cast_signed();
        let mut cost = [_mm_setr_epi32(0, never, never, never); N];
        work.last = [[[0; 4]; 51]; 4];
        work.above = [[[0; 4]; 48]; 4];
        for y in 0..SIDE {
            cost = cost.map(|c| _mm_or_si128(_mm_andnot_si128(_mm_set1_epi32(3), c), origin));
            let (mut recent, mut fourth, mut ahead) = ([zero; N], [zero; N], [zero; N]);
            for x in 0..SIDE {
                if x % 8 == 0 {
                    cost = cost.map(|c| {
                        let low = _mm_min_epu32(c, _mm_shuffle_epi32::<0x4E>(c));
                        let low = _mm_min_epu32(low, _mm_shuffle_epi32::<0xB1>(low));
                        let c = _mm_sub_epi32(c, _mm_andnot_si128(_mm_set1_epi32(0xFFF), low));
                        debug_assert!(_mm_movemask_epi8(_mm_cmpgt_epi32(c, _mm_set1_epi32(never | 3))) == 0, "paths drifted apart");
                        c
                    });
                }
                for b in 0..3 {
                    for j in 0..N {
                        let target = work.targets[j][(3 * y + b) * SIDE + x].unsigned_abs();
                        let mut far = None;
                        let row = tables.row((target, usize::from(b == 2)), &mut far);
                        let near = _mm_add_epi32(pick(load(&work.above[j][3 * x + b]), cost[j]), ahead[j]);
                        let near = _mm256_castsi128_si256(_mm_min_epu32(near, _mm_set1_epi32(63)));
                        let near = _mm512_castsi256_si512(_mm256_permutevar8x32_epi32(near, spread));
                        let index = _mm256_add_epi32(_mm512_castsi512_si256(_mm512_permutexvar_epi8(near, place)), section);
                        let [even, odd] = row.0.as_chunks::<16>().0 else { return };
                        let price = _mm512_permutex2var_epi32(load_half(even), _mm512_castsi256_si512(index), load_half(odd));
                        let key = _mm256_add_epi32(_mm256_permutevar8x32_epi32(_mm256_castsi128_si256(cost[j]), spread), from);
                        let key: __m256i = _mm256_add_epi32(key, _mm512_castsi512_si256(price));
                        let best = _mm_min_epu32(_mm256_castsi256_si128(key), _mm256_extracti128_si256::<1>(key));
                        store(&mut work.steps[j][3 * x + b], best);
                        let which = _mm_srli_epi32::<10>(best);
                        let level = _mm_and_si128(_mm_srli_epi32::<2>(best), byte);
                        let next = pick(_mm_dpbusd_epi32(fourth[j], recent[j], weights[b]), which);
                        ahead[j] = if b < 2 { _mm_add_epi32(next, level) } else { next };
                        let old = pick(recent[j], which);
                        fourth[j] = _mm_srli_epi32::<24>(old);
                        recent[j] = _mm_or_si128(_mm_slli_epi32::<8>(old), level);
                        cost[j] = _mm_andnot_si128(_mm_set1_epi32(0xFFC), best);
                    }
                }
            }
            let mut at = [origin; N];
            for x in (0..3 * SIDE).rev() {
                for j in 0..N {
                    let step = pick(load(&work.steps[j][x]), at[j]);
                    at[j] = _mm_srli_epi32::<10>(step);
                    let level = _mm_and_si128(_mm_srli_epi32::<2>(step), byte);
                    let old = pick(load(&work.last[j][x]), cost[j]);
                    store(&mut work.last[j][x], level);
                    let mut plain = [0; 4];
                    store(&mut plain, level);
                    work.kept[j][y][x] = plain.map(|v| v as u8);
                    let sum = _mm_add_epi32(_mm_add_epi32(level, _mm_slli_epi32::<1>(level)), load(&work.last[j][x + 3]));
                    store(&mut work.above[j][x], _mm_add_epi32(sum, old));
                }
            }
            for j in 0..N {
                store(&mut work.starts[j][y], cost[j]);
            }
        }
        for j in 0..N {
            store(&mut work.steps[j][0], cost[j]);
        }
    }
}
pub mod coding {
    #![expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "bits and small counts are cut out of wider words on purpose")]
    #![expect(clippy::inline_always, reason = "must inline into the target_feature copy")]
    #![expect(clippy::suboptimal_flops, reason = "codes must come out the same on every machine, with or without FMA")]
    use crate::modem::LEVEL;
    use std::sync::OnceLock;

    pub const LOUDEST: i8 = 24;
    /// The most bytes in a codeword, and the most bits one may send.
    pub const LONGEST: usize = 513;
    pub const SIZE: usize = 1 << 13;
    pub const LANES: usize = 8;
    const LEVELS: usize = SIZE.ilog2() as usize + 1;
    /// The mean soft value of an output that is known in advance.
    const CERTAIN: f64 = 3000.0;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Rate {
        TwoNinths,
        ThreeEighths,
        Half,
        TwoThirds,
        FiveSixths,
    }

    impl Rate {
        pub const ALL: [Self; 5] = [Self::TwoNinths, Self::ThreeEighths, Self::Half, Self::TwoThirds, Self::FiveSixths];

        /// Always even, so packets fill whole symbols.
        #[must_use]
        pub const fn coded_bits(self, bytes: usize) -> usize {
            let (up, down) = [(9, 2), (8, 3), (2, 1), (3, 2), (6, 5)][self as usize];
            2 * (4 * bytes * up).div_ceil(down)
        }

        /// The most bytes one codeword can carry.
        #[must_use]
        pub const fn longest(self) -> usize {
            let mut bytes = LONGEST;
            while self.coded_bits(bytes) > SIZE {
                bytes -= 1;
            }
            bytes
        }

        fn code(self, bytes: usize) -> &'static Code {
            static CODES: [[OnceLock<Code>; LONGEST + 1]; 5] = [const { [const { OnceLock::new() }; LONGEST + 1] }; 5];
            CODES[self as usize][bytes].get_or_init(|| Code::new(self, bytes))
        }
    }

    /// Which inputs of the polar transform carry data, and which outputs are sent.
    #[derive(Debug)]
    struct Code {
        size: usize,
        /// Outputs before this one are never sent. Outputs after the last one sent are always 0.
        skip: usize,
        data: Vec<u16>,
    }

    /// `1 / n`.
    const SHARES: [f64; 14] = {
        let (mut out, mut i) = ([0.0; 14], 1);
        while i < 14 {
            out[i] = 1.0 / i as u32 as f64;
            i += 1;
        }
        out
    };

    /// Plain arithmetic instead of the system's `exp` and `ln`, so that every machine builds the same codes.
    fn exp(x: f64) -> f64 {
        /// Adding this leaves no room for a fraction.
        const ROUND: f64 = 6_755_399_441_055_744.0;
        let whole = x * core::f64::consts::LOG2_E + ROUND - ROUND;
        let rest = x - whole * core::f64::consts::LN_2;
        let series = SHARES[1..10].iter().rev().fold(1.0, |sum, share| 1.0 + sum * rest * share);
        series * f64::from_bits(((1023.0 + whole).max(0.0) as u64) << 52)
    }

    fn ln(x: f64) -> f64 {
        /// The bits of a number near the square root of a half, so that `part` lies around 1.
        const LOW: u64 = 0x3FE6_A09E_0000_0000;
        let whole = (x.to_bits().wrapping_sub(LOW).cast_signed() >> 52) as i32;
        let part = f64::from_bits(x.to_bits().wrapping_sub((i64::from(whole) << 52).cast_unsigned()));
        let s = (part - 1.0) / (part + 1.0);
        let series = SHARES[1..14].iter().step_by(2).rev().fold(0.0, |sum, share| sum * (s * s) + share);
        f64::from(whole) * core::f64::consts::LN_2 + 2.0 * s * series
    }

    /// How reliable each input is, as the mean of its soft value, when the outputs have the means in `means`.
    /// Gaussian approximation (Trifonov 2012) with the one-piece formula of Chung et al. 2001.
    fn reliability(means: &[f64], out: &mut Vec<f64>) {
        if let [mean] = means {
            out.push(*mean);
            return;
        }
        let (a, b) = means.split_at(means.len() / 2);
        let chance = |mean: f64| if mean < 1e-9 { 1.0 } else { exp((0.0218 - 0.4527 * exp(0.86 * ln(mean))).min(0.0)) };
        let (mut last, mut same) = ((-1.0, -1.0), 0.0);
        let worse: Vec<f64> = a.iter().zip(b).map(|(&a, &b)| {
            if (a, b) != last {
                let (p, q) = (chance(a), chance(b));
                // Compared before rounding can blur it: a position that hears nothing must never carry data.
                let deaf = p.max(q) >= 1.0;
                (last, same) = ((a, b), if deaf { 0.0 } else { exp(ln((0.0218 - ln(p + q - p * q)) / 0.4527) / 0.86) });
            }
            same
        }).collect();
        reliability(&worse, out);
        let better: Vec<f64> = a.iter().zip(b).map(|(a, b)| (a + b).min(CERTAIN)).collect();
        reliability(&better, out);
    }

    impl Code {
        fn new(rate: Rate, bytes: usize) -> Self {
            /// Signal to noise power that each rate is built for: about where packets start to get through.
            const AIMS: [f64; 5] = [0.56, 0.93, 1.32, 2.09, 3.31];
            let sent = rate.coded_bits(bytes);
            let size = sent.next_power_of_two();
            let skip = if (rate as usize) < 2 { size - sent } else { 0 };
            let mean = |i: usize| if i < skip { 0.0 } else if i < skip + sent { 2.0 * AIMS[rate as usize] } else { CERTAIN };
            let mut reliable = Vec::with_capacity(size);
            reliability(&(0..size).map(mean).collect::<Vec<_>>(), &mut reliable);
            let mut data: Vec<u16> = (0..(skip + sent) as u16).collect();
            data.sort_by(|&a, &b| reliable[usize::from(b)].total_cmp(&reliable[usize::from(a)]).then(b.cmp(&a)));
            data.truncate(8 * bytes);
            data.sort_unstable();
            Self { size, skip, data }
        }
    }

    const CRC: [[u16; 256]; 8] = {
        let (mut out, mut i) = ([[0; 256]; 8], 0);
        while i < 256 * 8 {
            let (row, byte) = (i / 256, i % 256);
            let (mut value, mut bit) = (if row == 0 { byte as u16 } else { out[row - 1][byte] }, 0);
            while bit < 8 {
                value = value >> 1 ^ if value & 1 == 1 { 0xE905 } else { 0 };
                bit += 1;
            }
            out[row][byte] = value;
            i += 1;
        }
        out
    };

    #[must_use]
    pub fn crc16(data: &[u8]) -> u16 {
        let (words, rest) = data.as_chunks::<8>();
        let crc = words.iter().fold(0xFFFF, |crc: u16, word| {
            let word = (u64::from_le_bytes(*word) ^ u64::from(crc)).to_le_bytes();
            CRC.iter().rev().zip(word).fold(0, |sum, (row, byte)| sum ^ row[usize::from(byte)])
        });
        rest.iter().fold(crc, |crc, &byte| crc >> 8 ^ CRC[0][usize::from(crc as u8 ^ byte)])
    }

    const SCRAMBLE: [u64; 130] = {
        let (mut out, mut state, mut i) = ([0; 130], 0b1_1000_1110_0011_1000u32, 0);
        while i < 64 * 130 {
            let bit = state & 1;
            out[i / 64] |= (bit as u64) << (i % 64);
            state = state >> 1 | (bit ^ state >> 14 & 1) << 16;
            i += 1;
        }
        out
    };

    /// The 64 scrambler bits that start at bit `at`.
    #[must_use]
    pub fn scramble(at: usize) -> u64 {
        let (word, shift) = (at / 64, at % 64);
        ((u128::from(SCRAMBLE[word + 1]) << 64 | u128::from(SCRAMBLE[word])) >> shift) as u64
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Stream {
        bytes: Vec<u8>,
        len: usize,
    }

    impl Stream {
        #[must_use]
        pub fn bytes(&self) -> &[u8] {
            &self.bytes
        }

        #[must_use]
        pub const fn len(&self) -> usize {
            self.len
        }

        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.len == 0
        }

        /// Appends the lowest `count` bits, 64 at most.
        pub fn push(&mut self, bits: u64, count: usize) {
            let mut new = u128::from(bits) & ((1 << count) - 1);
            if let Some(last) = self.bytes.last_mut().filter(|_| !self.len.is_multiple_of(8)) {
                *last |= (new << (self.len % 8)) as u8;
                new >>= 8 - self.len % 8;
            }
            self.len += count;
            self.bytes.extend_from_slice(&new.to_le_bytes());
            self.bytes.truncate(self.len.div_ceil(8));
        }
    }

    /// The polar transform, which is its own inverse, on 64 codewords at once: bit `k` of every word is codeword `k`.
    fn transform(words: &mut [u64]) {
        let mut half = 1;
        while half < words.len() {
            for pair in words.chunks_exact_mut(2 * half) {
                let (a, b) = pair.split_at_mut(half);
                a.iter_mut().zip(b).for_each(|(a, b)| *a ^= *b);
            }
            half *= 2;
        }
    }

    /// Appends the polar codeword of `data`, scrambled.
    ///
    /// # Panics
    /// If `data` is empty or longer than `rate.longest()` bytes.
    pub fn encode(data: &[u8], rate: Rate, out: &mut Stream) {
        const PARTS: [u64; 6] = [
            0x5555_5555_5555_5555, 0x3333_3333_3333_3333, 0x0F0F_0F0F_0F0F_0F0F, 0x00FF_00FF_00FF_00FF, 0x0000_FFFF_0000_FFFF, 0xFFFF_FFFF,
        ];
        assert!(!data.is_empty() && data.len() <= rate.longest());
        let (code, sent) = (rate.code(data.len()), rate.coded_bits(data.len()));
        let mut words = [0u64; SIZE / 64 + 1];
        for (i, &at) in code.data.iter().enumerate() {
            words[usize::from(at / 64)] |= u64::from(data[i / 8] >> (i % 8) & 1) << (at % 64);
        }
        for word in &mut words[..code.size.div_ceil(64)] {
            for (i, part) in PARTS.iter().enumerate() {
                *word ^= *word >> (1 << i) & part;
            }
        }
        if code.size > 64 {
            transform(&mut words[..code.size / 64]);
        }
        for at in (0..sent).step_by(64) {
            let (word, shift) = ((code.skip + at) / 64, (code.skip + at) % 64);
            let bits = (u128::from(words[word + 1]) << 64 | u128::from(words[word])) >> shift;
            out.push(bits as u64 ^ scramble(at), 64.min(sent - at));
        }
    }

    #[inline(always)]
    fn soften_with(received: &[f32], scale: f32, soft: &mut [i8]) {
        let edge = f32::from(LOUDEST);
        for (soft, received) in soft.iter_mut().zip(received) {
            let up = (received * scale).max(-edge).min(edge) + edge + 0.5;
            // SAFETY: `max` turns NaN into the lower edge, so `up` always lies between 0.5 and twice the edge plus 0.5.
            *soft = (unsafe { up.to_int_unchecked::<i32>() } - i32::from(LOUDEST)) as i8;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn soften_fast(received: &[f32], scale: f32, soft: &mut [i8]) {
        soften_with(received, scale, soft);
    }

    /// Positive means a 0 bit. Low rates add up so many values that they need smaller ones, or the sums hit the limit
    /// of a byte and strong signals start to fail.
    ///
    /// # Panics
    /// If the slices differ in length.
    pub fn soften(received: &[f32], rate: Rate, soft: &mut [i8]) {
        assert_eq!(received.len(), soft.len());
        let scale = [2.0, 4.0, 6.0, 6.0, 6.0][rate as usize] / LEVEL;
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 was just detected.
            return unsafe { soften_fast(received, scale, soft) };
        }
        soften_with(received, scale, soft);
    }

    /// One byte for each guess of each packet: packet `k` owns lanes `8k..8k + 8`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(C, align(64))]
    struct Bytes([i8; 64]);

    /// What each guess has cost so far. The cheapest guess of every packet always costs 0.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(C, align(64))]
    struct Costs([u16; 64]);

    const ZERO: Bytes = Bytes([0; 64]);
    const STAY: Bytes = {
        let (mut out, mut i) = ([0; 64], 0);
        while i < 64 {
            out[i] = i as i8;
            i += 1;
        }
        Bytes(out)
    };
    /// Costs stop here, so that a cost and a guess number fit in 16 bits.
    const DEAR: u16 = 4095;

    /// A decoder's work on a block of `1 << log` outputs, whose first input is `at`.
    #[derive(Clone, Copy, Debug)]
    enum Task {
        /// Soft values for the first half, whatever the second half says.
        First,
        /// Soft values for the second half, now that the first is known.
        Second,
        Merge,
        /// No packet has data here.
        Empty,
        /// At most the last input carries data, so all outputs are equal.
        Repeat,
    }

    type Step = (Task, u8, u16);

    /// `before[i]` counts the inputs below `i` that carry data in any packet.
    fn schedule(before: &[u16], (at, log): (usize, u8), out: &mut Vec<Step>) {
        let (size, place) = (1 << log, at as u16);
        let count = before[at + size] - before[at];
        if count == 0 {
            out.push((Task::Empty, log, place));
        } else if log == 0 || count == 1 && before[at + size - 1] == before[at] {
            out.push((Task::Repeat, log, place));
        } else {
            out.push((Task::First, log, place));
            schedule(before, (at, log - 1), out);
            out.push((Task::Second, log, place));
            schedule(before, (at + size / 2, log - 1), out);
            out.push((Task::Merge, log, place));
        }
    }

    /// The steps of the list decoder, for 64 lanes. `Plain` and `Wide` must agree on every bit.
    trait Lanes {
        fn first(a: &[Bytes], b: &[Bytes], out: &mut [Bytes]);
        fn second(both: (&[Bytes], &[Bytes]), from: &Bytes, bits: &[Bytes], out: &mut [Bytes]);
        fn merge(a: &mut [Bytes], b: &[Bytes], from: &Bytes);
        fn pick(of: &Bytes, from: &Bytes) -> Bytes;
        /// What it costs every guess to claim that all outputs are 0, or that all are 1.
        fn price(soft: &[Bytes]) -> [Costs; 2];
        fn add(costs: &mut Costs, more: &Costs);
        /// Keeps the 8 cheapest of 16 guesses in each packet: where each came from, and its new bit. Packets that aren't
        /// `open` have no data here and only keep zeros.
        fn fork(costs: &mut Costs, price: &[Costs; 2], open: u64) -> (Bytes, Bytes);
        fn signs(bits: &[Bytes], out: &mut [u64]);
    }

    struct Plain;

    impl Lanes for Plain {
        fn first(a: &[Bytes], b: &[Bytes], out: &mut [Bytes]) {
            for ((a, b), out) in a.iter().zip(b).zip(out) {
                for ((&a, &b), out) in a.0.iter().zip(&b.0).zip(&mut out.0) {
                    let least = a.abs().min(b.abs());
                    *out = if a ^ b < 0 { -least } else { least };
                }
            }
        }

        fn second((a, b): (&[Bytes], &[Bytes]), from: &Bytes, bits: &[Bytes], out: &mut [Bytes]) {
            for (((a, b), bits), out) in a.iter().zip(b).zip(bits).zip(out) {
                let (a, b) = (Self::pick(a, from), Self::pick(b, from));
                for (i, out) in out.0.iter_mut().enumerate() {
                    *out = b.0[i].saturating_add((a.0[i] ^ bits.0[i]) - bits.0[i]).max(-127);
                }
            }
        }

        fn merge(a: &mut [Bytes], b: &[Bytes], from: &Bytes) {
            for (a, b) in a.iter_mut().zip(b) {
                *a = Self::pick(a, from);
                a.0.iter_mut().zip(&b.0).for_each(|(a, b)| *a ^= b);
            }
        }

        fn pick(of: &Bytes, from: &Bytes) -> Bytes {
            Bytes(from.0.map(|lane| of.0[usize::from(lane.cast_unsigned() & 63)]))
        }

        fn price(soft: &[Bytes]) -> [Costs; 2] {
            let mut out = [Costs([0; 64]); 2];
            for soft in soft {
                for (i, &soft) in soft.0.iter().enumerate() {
                    let claim = usize::from(soft > 0);
                    out[claim].0[i] = out[claim].0[i].saturating_add(u16::from(soft.unsigned_abs()));
                }
            }
            out
        }

        fn add(costs: &mut Costs, more: &Costs) {
            for (costs, more) in costs.0.as_chunks_mut::<8>().0.iter_mut().zip(more.0.as_chunks::<8>().0) {
                let sums: [u16; 8] = core::array::from_fn(|i| costs[i].saturating_add(more[i]));
                let least = sums.iter().fold(u16::MAX, |least, &sum| least.min(sum));
                *costs = sums.map(|sum| (sum - least).min(DEAR));
            }
        }

        fn fork(costs: &mut Costs, price: &[Costs; 2], open: u64) -> (Bytes, Bytes) {
            let (mut from, mut bits) = (STAY, ZERO);
            for (packet, costs) in costs.0.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let keys = |bit: usize| {
                    let mut keys: [u16; 8] = core::array::from_fn(|i| {
                        let cost = if bit == 0 || open >> (8 * packet) & 1 == 1 { costs[i].saturating_add(price[bit].0[8 * packet + i]) } else { DEAR };
                        cost.min(DEAR) << 4 | (8 * bit + i) as u16
                    });
                    keys.sort_unstable();
                    keys
                };
                let (zeros, ones) = (keys(0), keys(1));
                let least = zeros[0].min(ones[0]) >> 4;
                for (i, cost) in costs.iter_mut().enumerate() {
                    let key = zeros[i].min(ones[7 - i]);
                    *cost = (key >> 4) - least;
                    from.0[8 * packet + i] = (8 * packet) as i8 + (key & 7) as i8;
                    bits.0[8 * packet + i] = -((key >> 3 & 1) as i8);
                }
            }
            (from, bits)
        }

        fn signs(bits: &[Bytes], out: &mut [u64]) {
            for (bits, out) in bits.iter().zip(out) {
                *out = bits.0.iter().rev().fold(0, |word, &bit| word << 1 | u64::from(bit < 0));
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    struct Wide;

    #[cfg(target_arch = "x86_64")]
    mod wide {
        use super::{Bytes, Costs, DEAR, STAY};
        use core::arch::x86_64::{
            __m512i, _mm512_abs_epi8, _mm512_adds_epi8, _mm512_adds_epu16, _mm512_and_si512,
            _mm512_castsi256_si512, _mm512_castsi512_si256, _mm512_cvtepi16_epi8, _mm512_cvtepu8_epi16, _mm512_extracti64x4_epi64,
            _mm512_inserti64x4, _mm512_load_si512, _mm512_mask_blend_epi16, _mm512_mask_sub_epi8, _mm512_max_epi8, _mm512_max_epu16,
            _mm512_min_epu8, _mm512_min_epu16, _mm512_movepi8_mask, _mm512_movm_epi8, _mm512_or_si512, _mm512_permutexvar_epi8,
            _mm512_set1_epi8, _mm512_set1_epi16, _mm512_setzero_si512, _mm512_shuffle_epi8, _mm512_slli_epi16, _mm512_srli_epi16,
            _mm512_store_si512, _mm512_sub_epi8, _mm512_sub_epi16, _mm512_test_epi8_mask, _mm512_xor_si512,
        };

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn load(from: &Bytes) -> __m512i {
            // SAFETY: `Bytes` is 64 readable bytes, aligned to 64.
            unsafe { _mm512_load_si512(from.0.as_ptr().cast()) }
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn store(to: &mut Bytes, value: __m512i) {
            // SAFETY: `Bytes` is 64 writable bytes, aligned to 64.
            unsafe { _mm512_store_si512(to.0.as_mut_ptr().cast(), value) }
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn load_costs(from: &Costs) -> [__m512i; 2] {
            // SAFETY: `Costs` is 128 readable bytes, aligned to 64.
            unsafe { [_mm512_load_si512(from.0.as_ptr().cast()), _mm512_load_si512(from.0.as_ptr().add(32).cast())] }
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn store_costs([low, high]: [__m512i; 2]) -> Costs {
            let mut out = Costs([0; 64]);
            // SAFETY: `Costs` is 128 writable bytes, aligned to 64.
            unsafe {
                _mm512_store_si512(out.0.as_mut_ptr().cast(), low);
                _mm512_store_si512(out.0.as_mut_ptr().add(32).cast(), high);
            }
            out
        }

        /// Eight 16-bit numbers, one for each hex digit of `digits` from the right, as `digit * times + plus`.
        const fn eight(digits: u32, times: u16, plus: u16) -> Costs {
            let (mut out, mut i) = ([0; 64], 0);
            while i < 64 {
                out[i] = (digits >> (4 * (i % 8)) & 15) as u16 * times + plus;
                i += 1;
            }
            Costs(out)
        }

        /// Reorders each packet's eight costs. The digits of `ORDER` from the right say which cost goes first.
        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn swap<const ORDER: u32>(value: __m512i) -> __m512i {
            _mm512_shuffle_epi8(value, load_costs(const { &eight(ORDER, 0x0202, 0x0100) })[0])
        }

        /// Compares each number with its partner. Places marked in `HIGH` keep the larger one.
        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn exchange<const PARTNER: u32, const HIGH: u32>(value: __m512i) -> __m512i {
            let other = swap::<PARTNER>(value);
            _mm512_mask_blend_epi16(HIGH * 0x0101_0101, _mm512_min_epu16(value, other), _mm512_max_epu16(value, other))
        }

        /// Bitonic sort of every packet's eight numbers.
        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        fn sort(value: __m512i) -> __m512i {
            let value = exchange::<0x6745_2301, 0b1010_1010>(value);
            let value = exchange::<0x4567_0123, 0b1100_1100>(value);
            let value = exchange::<0x6745_2301, 0b1010_1010>(value);
            let value = exchange::<0x0123_4567, 0b1111_0000>(value);
            let value = exchange::<0x5476_1032, 0b1100_1100>(value);
            exchange::<0x6745_2301, 0b1010_1010>(value)
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn first(a: &[Bytes], b: &[Bytes], out: &mut [Bytes]) {
            for ((a, b), out) in a.iter().zip(b).zip(out) {
                let (a, b) = (load(a), load(b));
                let least = _mm512_min_epu8(_mm512_abs_epi8(a), _mm512_abs_epi8(b));
                store(out, _mm512_mask_sub_epi8(least, _mm512_movepi8_mask(_mm512_xor_si512(a, b)), _mm512_setzero_si512(), least));
            }
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn second((a, b): (&[Bytes], &[Bytes]), from: &Bytes, bits: &[Bytes], out: &mut [Bytes]) {
            let (from, lowest) = (load(from), _mm512_set1_epi8(-127));
            for (((a, b), bits), out) in a.iter().zip(b).zip(bits).zip(out) {
                let (a, b) = (_mm512_permutexvar_epi8(from, load(a)), _mm512_permutexvar_epi8(from, load(b)));
                let a = _mm512_sub_epi8(_mm512_xor_si512(a, load(bits)), load(bits));
                store(out, _mm512_max_epi8(lowest, _mm512_adds_epi8(b, a)));
            }
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn merge(a: &mut [Bytes], b: &[Bytes], from: &Bytes) {
            for (a, b) in a.iter_mut().zip(b) {
                store(a, _mm512_xor_si512(_mm512_permutexvar_epi8(load(from), load(a)), load(b)));
            }
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn pick(of: &Bytes, from: &Bytes) -> Bytes {
            let mut out = STAY;
            store(&mut out, _mm512_permutexvar_epi8(load(from), load(of)));
            out
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn price(soft: &[Bytes]) -> [Costs; 2] {
            let zero = _mm512_setzero_si512();
            let mut sums = [[zero; 2]; 2];
            for soft in soft {
                let soft = load(soft);
                for (sums, cost) in sums.iter_mut().zip([_mm512_max_epi8(zero, _mm512_sub_epi8(zero, soft)), _mm512_max_epi8(zero, soft)]) {
                    sums[0] = _mm512_adds_epu16(sums[0], _mm512_cvtepu8_epi16(_mm512_castsi512_si256(cost)));
                    sums[1] = _mm512_adds_epu16(sums[1], _mm512_cvtepu8_epi16(_mm512_extracti64x4_epi64::<1>(cost)));
                }
            }
            [store_costs(sums[0]), store_costs(sums[1])]
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn add(costs: &mut Costs, more: &Costs) {
            let (old, more) = (load_costs(costs), load_costs(more));
            *costs = store_costs([0, 1].map(|i| {
                let sum = _mm512_adds_epu16(old[i], more[i]);
                let least = _mm512_min_epu16(sum, swap::<0x3210_7654>(sum));
                let least = _mm512_min_epu16(least, swap::<0x5476_1032>(least));
                let least = _mm512_min_epu16(least, swap::<0x6745_2301>(least));
                _mm512_min_epu16(_mm512_sub_epi16(sum, least), _mm512_set1_epi16(DEAR.cast_signed()))
            }));
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn fork(costs: &mut Costs, price: &[Costs; 2], open: u64) -> (Bytes, Bytes) {
            let (old, zeros, ones) = (load_costs(costs), load_costs(&price[0]), load_costs(&price[1]));
            let dear = _mm512_set1_epi16(DEAR.cast_signed());
            let both = [0, 1].map(|i| {
                let zeros = _mm512_min_epu16(dear, _mm512_adds_epu16(old[i], zeros[i]));
                let ones = _mm512_min_epu16(dear, _mm512_adds_epu16(old[i], ones[i]));
                let ones = _mm512_mask_blend_epi16((open >> (32 * i) & 0xFFFF_FFFF) as u32, dear, ones);
                let zeros = sort(_mm512_or_si512(_mm512_slli_epi16::<4>(zeros), load_costs(const { &eight(0x7654_3210, 1, 0) })[0]));
                let ones = sort(_mm512_or_si512(_mm512_slli_epi16::<4>(ones), load_costs(const { &eight(0x7654_3210, 1, 8) })[0]));
                let least = swap::<0>(_mm512_min_epu16(zeros, ones));
                let keys = _mm512_min_epu16(zeros, swap::<0x0123_4567>(ones));
                (keys, _mm512_sub_epi16(_mm512_srli_epi16::<4>(keys), _mm512_srli_epi16::<4>(least)))
            });
            *costs = store_costs(both.map(|(_, costs)| costs));
            let [low, high] = both.map(|(keys, _)| _mm512_cvtepi16_epi8(keys));
            let keys = _mm512_inserti64x4::<1>(_mm512_castsi256_si512(low), high);
            let (mut from, mut bits) = (STAY, STAY);
            let packet = _mm512_and_si512(load(&STAY), _mm512_set1_epi8(56));
            store(&mut from, _mm512_or_si512(packet, _mm512_and_si512(keys, _mm512_set1_epi8(7))));
            store(&mut bits, _mm512_movm_epi8(_mm512_test_epi8_mask(keys, _mm512_set1_epi8(8))));
            (from, bits)
        }

        #[inline]
        #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
        pub fn signs(bits: &[Bytes], out: &mut [u64]) {
            for (bits, out) in bits.iter().zip(out) {
                *out = _mm512_movepi8_mask(load(bits));
            }
        }
    }

    /// Hands a step to its AVX-512 twin.
    #[cfg(target_arch = "x86_64")]
    macro_rules! widen {
        ($(fn $name:ident($($part:ident: $kind:ty),*) $(-> $out:ty)?;)*) => {
            impl Lanes for Wide {
                $(
                    #[inline(always)]
                    fn $name($($part: $kind),*) $(-> $out)? {
                        // SAFETY: `Wide` is private and only used by `decode_wide`, which needs the same features.
                        unsafe { wide::$name($($part),*) }
                    }
                )*
            }
        };
    }

    #[cfg(target_arch = "x86_64")]
    widen! {
        fn first(a: &[Bytes], b: &[Bytes], out: &mut [Bytes]);
        fn second(both: (&[Bytes], &[Bytes]), from: &Bytes, bits: &[Bytes], out: &mut [Bytes]);
        fn merge(a: &mut [Bytes], b: &[Bytes], from: &Bytes);
        fn pick(of: &Bytes, from: &Bytes) -> Bytes;
        fn price(soft: &[Bytes]) -> [Costs; 2];
        fn add(costs: &mut Costs, more: &Costs);
        fn fork(costs: &mut Costs, price: &[Costs; 2], open: u64) -> (Bytes, Bytes);
        fn signs(bits: &[Bytes], out: &mut [u64]);
    }

    /// Successive cancellation list decoding (Tal and Vardy 2015) with 8 guesses. Guesses never move: every block
    /// remembers where its guesses came from, and values are looked up through that.
    #[derive(Clone, Debug)]
    struct Work {
        /// Soft values of the blocks in progress. A block of `n` outputs lives at `n..2n`.
        soft: Vec<Bytes>,
        bits: Vec<Bytes>,
        costs: Costs,
        /// For each block size, where the guesses came from after its last block and after its first half.
        from: [[Bytes; 2]; LEVELS],
        words: Vec<u64>,
    }

    #[inline(always)]
    fn decode_with<L: Lanes>(work: &mut Work, steps: &[Step], open: &[u64]) {
        work.costs = Costs(core::array::from_fn(|i| if i % 8 == 0 { 0 } else { DEAR }));
        for &(task, log, at) in steps {
            let (log, size, at) = (usize::from(log), 1 << log, usize::from(at));
            let half = size / 2;
            let (soft, above) = work.soft.split_at_mut(size);
            let above = &above[..size];
            let bits = &mut work.bits[at..at + size];
            match task {
                Task::First => L::first(&above[..half], &above[half..], &mut soft[half..]),
                Task::Second => {
                    let from = work.from[log - 1][0];
                    work.from[log][1] = from;
                    L::second(above.split_at(half), &from, &bits[..half], &mut soft[half..]);
                }
                Task::Merge => {
                    let from = work.from[log - 1][0];
                    work.from[log][0] = L::pick(&work.from[log][1], &from);
                    let (a, b) = bits.split_at_mut(half);
                    L::merge(a, b, &from);
                }
                Task::Empty => {
                    L::add(&mut work.costs, &L::price(above)[0]);
                    bits.fill(ZERO);
                    work.from[log][0] = STAY;
                }
                Task::Repeat => {
                    let (from, bit) = L::fork(&mut work.costs, &L::price(above), open[at + size - 1]);
                    bits.fill(bit);
                    work.from[log][0] = from;
                }
            }
        }
        L::signs(&work.bits[..work.words.len()], &mut work.words);
        transform(&mut work.words);
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    fn decode_wide(work: &mut Work, steps: &[Step], open: &[u64]) {
        decode_with::<Wide>(work, steps, open);
    }

    /// Swaps rows and columns of 8 by 8 bits (Hacker's Delight, 7-3).
    const fn flip(mut bits: u64) -> u64 {
        let mut swap = (bits ^ bits >> 7) & 0x00AA_00AA_00AA_00AA;
        bits ^= swap ^ swap << 7;
        swap = (bits ^ bits >> 14) & 0x0000_CCCC_0000_CCCC;
        bits ^= swap ^ swap << 14;
        swap = (bits ^ bits >> 28) & 0xF0F0_F0F0;
        bits ^ swap ^ swap << 28
    }

    #[derive(Clone, Debug)]
    struct Job {
        soft: Vec<i8>,
        code: &'static Code,
        out: Vec<u8>,
        good: bool,
    }

    /// Decodes codewords that end in a CRC-16, up to eight at once: `load` each, `run`, then `read` them back.
    #[derive(Clone, Debug)]
    pub struct Decoder {
        jobs: Vec<Job>,
        used: usize,
        work: Work,
        steps: Vec<Step>,
        /// For each input, the lanes of the packets that have data there.
        open: Vec<u64>,
        before: Vec<u16>,
        /// Byte `g` of every word belongs to guess `g`.
        guesses: Vec<u64>,
        fast: bool,
    }

    impl Default for Decoder {
        fn default() -> Self {
            #[cfg(target_arch = "x86_64")]
            let fast = is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512bw") && is_x86_feature_detected!("avx512vbmi");
            #[cfg(not(target_arch = "x86_64"))]
            let fast = false;
            Self { fast, ..Self::portable() }
        }
    }

    impl Decoder {
        #[must_use]
        pub const fn portable() -> Self {
            let work = Work { soft: Vec::new(), bits: Vec::new(), costs: Costs([0; 64]), from: [[STAY; 2]; LEVELS], words: Vec::new() };
            Self { jobs: Vec::new(), used: 0, work, steps: Vec::new(), open: Vec::new(), before: Vec::new(), guesses: Vec::new(), fast: false }
        }

        /// # Panics
        /// If eight codewords are waiting, or `soft` isn't exactly as long as the coded form of `bytes` bytes.
        pub fn load(&mut self, soft: &[i8], rate: Rate, bytes: usize) {
            assert!(self.used < LANES && (2..=rate.longest()).contains(&bytes) && soft.len() == rate.coded_bits(bytes));
            let code = rate.code(bytes);
            if self.jobs.len() == self.used {
                self.jobs.push(Job { soft: Vec::new(), code, out: Vec::new(), good: false });
            }
            let job = &mut self.jobs[self.used];
            self.used += 1;
            job.code = code;
            job.soft.clear();
            job.soft.resize(code.skip, 0);
            for (at, soft) in soft.chunks(64).enumerate() {
                let flip = scramble(64 * at);
                job.soft.extend(soft.iter().enumerate().map(|(i, &v)| if flip >> i & 1 == 1 { -v.max(-127) } else { v.max(-127) }));
            }
            job.soft.resize(code.size, 127);
        }

        pub fn run(&mut self) {
            let mut waiting: Vec<usize> = (0..core::mem::take(&mut self.used)).collect();
            while let Some(&one) = waiting.first() {
                let size = self.jobs[one].code.size;
                let now: Vec<usize> = waiting.extract_if(.., |job| self.jobs[*job].code.size == size).collect();
                self.decode(&now, size);
            }
        }

        fn decode(&mut self, jobs: &[usize], size: usize) {
            let work = &mut self.work;
            if work.bits.len() < size {
                work.soft.resize(2 * size, ZERO);
                work.bits.resize(size, ZERO);
            }
            work.words.resize(size, 0);
            self.open.clear();
            self.open.resize(size, 0);
            for soft in &mut work.soft[size..2 * size] {
                *soft = ZERO;
            }
            for (k, &job) in jobs.iter().enumerate() {
                for (to, &soft) in work.soft[size..2 * size].iter_mut().zip(&self.jobs[job].soft) {
                    to.0.as_chunks_mut::<8>().0[k] = [soft; 8];
                }
                for &at in &self.jobs[job].code.data {
                    self.open[usize::from(at)] |= 255 << (8 * k);
                }
            }
            self.before.clear();
            self.before.push(0);
            let mut count = 0;
            self.before.extend(self.open.iter().map(|open| {
                count += u16::from(*open != 0);
                count
            }));
            self.steps.clear();
            schedule(&self.before, (0, size.ilog2() as u8), &mut self.steps);
            #[cfg(target_arch = "x86_64")]
            if self.fast {
                // SAFETY: `fast` is only set once every feature was detected.
                unsafe { decode_wide(work, &self.steps, &self.open) };
            }
            if !self.fast {
                decode_with::<Plain>(work, &self.steps, &self.open);
            }
            for (k, &job) in jobs.iter().enumerate() {
                let Job { code, out, good, .. } = &mut self.jobs[job];
                self.guesses.clear();
                self.guesses.extend(code.data.as_chunks::<8>().0.iter().map(|places| {
                    flip(u64::from_le_bytes(places.map(|at| (work.words[usize::from(at)] >> (8 * k)) as u8)))
                }));
                let mut order: [usize; 8] = core::array::from_fn(|guess| guess);
                order.sort_by_key(|&guess| work.costs.0[8 * k + guess]);
                let mut read = |guess: usize| {
                    out.clear();
                    out.extend(self.guesses.iter().map(|bytes| (bytes >> (8 * guess)) as u8));
                    crc16(out) == 0
                };
                *good = order.iter().any(|&guess| read(guess));
                if !*good {
                    read(order[0]);
                }
            }
        }

        /// The codeword loaded at `place`, and whether its CRC fits. If no guess fits, it's the likeliest one.
        #[must_use]
        pub fn read(&self, place: usize) -> (&[u8], bool) {
            (&self.jobs[place].out, self.jobs[place].good)
        }
    }
}

pub mod packet {
    #![expect(clippy::cast_possible_truncation, reason = "header fields are cut out of a 32-bit word")]
    #![expect(clippy::cast_precision_loss, reason = "a packet has few symbols")]
    #![expect(clippy::suboptimal_flops, reason = "without FMA, `mul_add` is a slow library call")]
    use crate::codec::{Layer, Packet, Picture, STEPS, Sender};
    use crate::coding::{self, Decoder, LANES, Rate, Stream, crc16, encode, soften};
    use crate::image::Image;
    use crate::modem::LEVEL;

    /// The most tiles a picture may have.
    pub const MOST: usize = 1 << 10;
    pub const LONGEST: usize = coding::LONGEST - 2;
    pub const PREAMBLE: &[u8; 63] = b"110111011001101010111111000001000011000101001111010001110010010";
    const DOUBLED: u128 = {
        let (mut out, mut i) = (0, 0);
        while i < PREAMBLE.len() {
            out |= if PREAMBLE[i] == b'1' { 0b11 << (2 * i) } else { 0 };
            i += 1;
        }
        out
    };
    /// A header is four bytes and their CRC.
    const HEADER: (Rate, usize) = (Rate::TwoNinths, 6);
    pub const HEADER_AT: usize = 2 * PREAMBLE.len();
    pub const PAYLOAD_AT: usize = HEADER_AT + HEADER.0.coded_bits(HEADER.1);

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Header {
        pub layer: Layer,
        pub rate: Rate,
        /// Tiles in this packet: a power of two, up to `MOST`.
        pub each: u16,
        pub group: u16,
        pub bytes: u16,
        pub step: u8,
        pub image: u8,
    }

    impl Header {
        #[must_use]
        pub fn pack(self) -> [u8; 4] {
            // The highest set bit of the slot says how many tiles the packet holds, the rest which group it is.
            let slot = (MOST as u32).checked_div(self.each.into()).unwrap_or(0) + u32::from(self.group);
            let kind = self.layer as u32 * Rate::ALL.len() as u32 + self.rate as u32;
            let fields = [(kind, 4), (slot, 11), (self.bytes.into(), 9), (self.step.into(), 4), (self.image.into(), 4)];
            fields.iter().rev().fold(0, |word, (value, bits)| word << bits | value & ((1 << bits) - 1)).to_le_bytes()
        }

        #[must_use]
        pub fn unpack(bytes: [u8; 4]) -> Option<Self> {
            let mut word = u32::from_le_bytes(bytes);
            let mut take = |bits: u32| {
                let value = word & ((1 << bits) - 1);
                word >>= bits;
                value
            };
            let (kind, slot) = (take(4) as usize, take(11) as u16);
            let sets = 1 << slot.checked_ilog2()?;
            Some(Self {
                layer: *Layer::ALL.get(kind / Rate::ALL.len())?,
                rate: Rate::ALL[kind % Rate::ALL.len()],
                each: MOST as u16 / sets,
                group: slot - sets,
                bytes: take(9) as u16,
                step: take(4) as u8,
                image: take(4) as u8,
            })
            .filter(|header| usize::from(header.bytes) + 2 <= header.rate.longest())
        }

        #[must_use]
        pub const fn symbols(self) -> usize {
            PAYLOAD_AT / 2 + self.rate.coded_bits(self.bytes as usize + 2) / 2
        }

        /// Finds the packet's tiles, or `None` if the picture has no such group. Tiles in a group never touch
        /// unless the group is too large a share of the picture: rows are skewed when they would line up.
        #[must_use]
        pub fn tiles(self, picture: &Picture, out: &mut Vec<usize>) -> Option<()> {
            let (count, across) = (picture.tiles(), picture.across());
            let apart = count.div_ceil(usize::from(self.each).max(1));
            let skew = usize::from(across % apart == 0);
            out.clear();
            out.extend((self.group.into()..count).step_by(apart).map(|i| i - i % across + (i + i / across * skew) % across));
            (usize::from(self.group) < apart).then_some(())
        }
    }

    /// How strongly a packet is protected.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Code {
        pub rate: Rate,
        pub copies: u8,
    }

    impl Code {
        #[must_use]
        pub const fn once(rate: Rate) -> Self {
            Self { rate, copies: 1 }
        }
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Plan {
        /// Tiles per packet for each layer: powers of two, up to `MOST`, or 0 to leave the layer out.
        pub tiles: [u16; 3],
        /// Packets of a layer take turns through its four codes.
        pub codes: [[Code; 4]; 3],
        pub steps: [u8; 3],
        /// Whether previews carry spares of each other.
        pub spare: bool,
    }

    #[derive(Clone, Debug, Default)]
    pub struct Sent {
        pub stream: Stream,
        pub frames: Vec<(usize, Header)>,
    }

    impl Sent {
        #[must_use]
        pub fn starts(&self) -> Vec<usize> {
            self.frames.iter().map(|&(at, _)| at).collect()
        }
    }

    fn write_header(header: Header, out: &mut Stream) {
        out.push(DOUBLED as u64, 64);
        out.push((DOUBLED >> 64) as u64, HEADER_AT - 64);
        let ([a, b, c, d], [low, high]) = (header.pack(), crc16(&header.pack()).to_le_bytes());
        encode(&[a, b, c, d, low, high], HEADER.0, out);
    }

    /// A layer's extra copies follow once the whole layer has been sent, so that copies sit far apart.
    ///
    /// Layers whose packets would be too long get smaller packets, then coarser steps once a packet holds one tile.
    ///
    /// `None` if the picture is empty or has more than `MOST` tiles, or if the plan's sizes aren't powers of two or 0.
    #[must_use]
    pub fn send(image: &Image, number: u8, plan: &Plan) -> Option<Sent> {
        let mut sender = Sender::new(image)?;
        sender.spare = plan.spare;
        let count = sender.picture().tiles();
        if count > MOST || plan.tiles.iter().any(|&each| each.count_ones() > 1 || usize::from(each) > MOST) {
            return None;
        }
        let (mut sent, mut tiles, mut packets) = (Sent::default(), Vec::new(), Vec::new());
        for (i, layer) in Layer::ALL.into_iter().enumerate().filter(|&(i, _)| plan.tiles[i] > 0) {
            let mut each = plan.tiles[i];
            'smaller: loop {
                packets.clear();
                for group in 0..count.div_ceil(each.into()) as u16 {
                    let Code { rate, copies } = plan.codes[i][usize::from(group) % 4];
                    let mut header = Header { layer, rate, each, group, bytes: 0, step: plan.steps[i], image: number % 16 };
                    header.tiles(sender.picture(), &mut tiles)?;
                    let mut payload = Vec::with_capacity(LONGEST + 2);
                    sender.pack(&Packet { layer, step: header.step, tiles: &tiles }, &mut payload)?;
                    while payload.len() + 2 > rate.longest() {
                        if each > 1 {
                            each /= 2;
                            continue 'smaller;
                        }
                        header.step = Some(header.step + 1).filter(|&s| s < STEPS)?;
                        payload.clear();
                        sender.pack(&Packet { layer, step: header.step, tiles: &tiles }, &mut payload)?;
                    }
                    header.bytes = payload.len() as u16;
                    payload.extend(crc16(&payload).to_le_bytes());
                    packets.push((header, payload, copies));
                }
                break;
            }
            for copy in 0..packets.iter().map(|p| p.2).max().unwrap_or(0) {
                for (header, payload, _) in packets.iter().filter(|p| p.2 > copy) {
                    sent.frames.push((sent.stream.len() / 2, *header));
                    write_header(*header, &mut sent.stream);
                    encode(payload, header.rate, &mut sent.stream);
                }
            }
        }
        Some(sent)
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Lost {
        Short,
        Header,
        Stranger,
        Payload(Header),
        Codec(Header),
    }

    /// A packet whose header was read: the header as a number, the header, and which start it came from.
    type Found = (u32, Header, usize);

    /// The signs of everything the receiver knows once it has read the header.
    pub(crate) fn known(header: Header) -> [f32; PAYLOAD_AT] {
        let mut sent = Stream::default();
        write_header(header, &mut sent);
        let bits = sent.bytes();
        core::array::from_fn(|i| if bits[i / 8] >> (i % 8) & 1 == 1 { -1.0 } else { 1.0 })
    }

    /// Keeps one broken value from ruining a sum.
    const fn tame(value: f32) -> f32 {
        value.max(-8.0).min(8.0)
    }

    /// The best weight for a copy, which is its strength over its noise, and its strength.
    fn weigh(heard: &[f32], signs: &[f32; PAYLOAD_AT]) -> (f32, f32) {
        let (along, energy) = heard.iter().zip(signs).fold((0.0, 0.0), |(along, energy), (&value, sign)| {
            let value = tame(value);
            (along + value * sign, energy + value * value)
        });
        let (level, energy) = ((along / PAYLOAD_AT as f32).max(1e-3), energy / PAYLOAD_AT as f32);
        (level / (energy - level * level).max(1e-3 * energy).max(1e-9), level)
    }

    pub struct Receiver {
        picture: Picture,
        image: u8,
        decoder: Decoder,
        soft: Vec<i8>,
        /// What was decoded for each start, and whether its CRC fits.
        payloads: Vec<([u8; LONGEST + 2], bool)>,
        total: Vec<f32>,
        tiles: Vec<usize>,
    }

    impl Receiver {
        #[must_use]
        pub fn new(width: usize, height: usize, number: u8) -> Option<Self> {
            let (picture, soft, total) = (Picture::blank(width, height)?, vec![0; coding::SIZE], vec![0.0; coding::SIZE]);
            Some(Self { picture, image: number % 16, decoder: Decoder::default(), soft, payloads: Vec::new(), total, tiles: Vec::new() })
        }

        #[must_use]
        pub const fn picture(&mut self) -> &mut Picture {
            &mut self.picture
        }

        fn load(&mut self, coded: &[f32], rate: Rate, bytes: usize) {
            let soft = &mut self.soft[..coded.len()];
            soften(coded, rate, soft);
            self.decoder.load(soft, rate, bytes);
        }

        fn header(&mut self, lane: usize) -> Result<Header, Lost> {
            let (&[a, b, c, d, ..], true) = self.decoder.read(lane) else { return Err(Lost::Header) };
            let header = Header::unpack([a, b, c, d]).ok_or(Lost::Header)?;
            let ours = header.image == self.image && header.tiles(&self.picture, &mut self.tiles).is_some();
            if ours { Ok(header) } else { Err(Lost::Stranger) }
        }

        fn deliver(&mut self, header: Header, (payload, good): ([u8; LONGEST + 2], bool)) -> Result<Header, Lost> {
            if !good {
                return Err(Lost::Payload(header));
            }
            header.tiles(&self.picture, &mut self.tiles).ok_or(Lost::Stranger)?;
            let packet = Packet { layer: header.layer, step: header.step, tiles: &self.tiles };
            self.picture.unpack(&packet, &payload[..usize::from(header.bytes)]).ok_or(Lost::Codec(header))?;
            Ok(header)
        }

        pub(crate) fn headers(&mut self, received: &[f32], starts: &[usize]) -> Vec<Result<Header, Lost>> {
            let mut results = vec![Err(Lost::Short); starts.len()];
            for (starts, results) in starts.chunks(LANES).zip(results.chunks_mut(LANES)) {
                for (&start, result) in starts.iter().zip(&mut *results) {
                    let Some(coded) = received.get(2 * start..).and_then(|r| r.get(HEADER_AT..PAYLOAD_AT)) else { continue };
                    self.load(coded, HEADER.0, HEADER.1);
                    *result = Err(Lost::Header);
                }
                self.decoder.run();
                for (lane, result) in results.iter_mut().filter(|r| **r == Err(Lost::Header)).enumerate() {
                    *result = self.header(lane);
                }
            }
            results
        }

        /// Decodes every group of copies into the payload of its first member.
        fn payloads(&mut self, (received, starts): (&[f32], &[usize]), groups: &[&[Found]]) {
            for batch in groups.chunks(LANES) {
                for &copies in batch {
                    let (_, header, first) = copies[0];
                    let bytes = usize::from(header.bytes) + 2;
                    let count = header.rate.coded_bits(bytes);
                    let coded = |i: usize| &received[2 * starts[i] + PAYLOAD_AT..][..count];
                    if copies.len() == 1 {
                        self.load(coded(first), header.rate, bytes);
                        continue;
                    }
                    self.total[..count].fill(0.0);
                    let signs = known(header);
                    let mut strength = 0.0;
                    for &(_, _, i) in copies {
                        let (weight, level) = weigh(&received[2 * starts[i]..][..PAYLOAD_AT], &signs);
                        strength += weight * level;
                        self.total.iter_mut().zip(coded(i)).for_each(|(sum, value)| *sum += weight * tame(*value));
                    }
                    self.total[..count].iter_mut().for_each(|sum| *sum *= LEVEL / strength);
                    soften(&self.total[..count], header.rate, &mut self.soft[..count]);
                    self.decoder.load(&self.soft[..count], header.rate, bytes);
                }
                self.decoder.run();
                for (lane, copies) in batch.iter().enumerate() {
                    let ((bytes, good), (to, fits)) = (self.decoder.read(lane), &mut self.payloads[copies[0].2]);
                    to[..bytes.len()].copy_from_slice(bytes);
                    *fits = good;
                }
            }
        }

        /// Receives the packets that start at the symbols in `starts`, eight at a time. Packets with equal headers
        /// are copies and get added up. The picture only changes for packets that pass every check, in the order given.
        pub fn receive_all(&mut self, received: &[f32], starts: &[usize]) -> Vec<Result<Header, Lost>> {
            let mut results = self.headers(received, starts);
            let mut found: Vec<Found> = Vec::with_capacity(starts.len());
            for (i, result) in results.iter_mut().enumerate() {
                let Ok(header) = *result else { continue };
                if 2 * (starts[i] + header.symbols()) > received.len() {
                    *result = Err(Lost::Short);
                } else {
                    found.push((u32::from_le_bytes(header.pack()), header, i));
                }
            }
            // Codewords of similar length share most of their data positions, which makes batches of them quicker.
            found.sort_unstable_by_key(|&(key, header, i)| (header.symbols(), key, i));
            let groups: Vec<&[Found]> = found.chunk_by(|a, b| a.0 == b.0).collect();
            self.payloads.resize(self.payloads.len().max(starts.len()), ([0; LONGEST + 2], false));
            self.payloads((received, starts), &groups);
            // A copy with a clean header and a wrecked payload can spoil the sum, so then each gets its own try.
            let alone: Vec<&[Found]> = groups.iter().filter(|g| g.len() > 1 && !self.payloads[g[0].2].1).flat_map(|g| g.chunks(1)).collect();
            self.payloads((received, starts), &alone);
            let mut first: Vec<usize> = (0..starts.len()).collect();
            for group in groups {
                let best = group.iter().find(|one| self.payloads[one.2].1).unwrap_or(&group[0]).2;
                self.payloads[group[0].2] = self.payloads[best];
                for one in group {
                    first[one.2] = group[0].2;
                }
            }
            for i in 0..starts.len() {
                if first[i] < i {
                    results[i] = results[first[i]];
                } else if let Ok(header) = results[i] {
                    results[i] = self.deliver(header, self.payloads[i]);
                }
            }
            results
        }

        /// `received` starts at the packet's first symbol and may run past its end.
        ///
        /// # Errors
        /// Says which check failed.
        pub fn receive(&mut self, received: &[f32]) -> Result<Header, Lost> {
            self.receive_all(received, &[0]).pop().unwrap_or(Err(Lost::Short))
        }
    }
}

pub mod sync {
    #![expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, reason = "positions stay far below 2^52, signals are f32")]
    #![expect(clippy::cast_sign_loss, reason = "positions are never negative")]
    #![expect(clippy::suboptimal_flops, reason = "without FMA, `mul_add` is a slow library call")]
    use crate::coding::Stream;
    use crate::modem::LEVEL;
    use crate::packet::{Header, Lost, PAYLOAD_AT, PREAMBLE, Receiver, known};
    use crate::wave::{DELAY, Matched, SAMPLES, TAPS, late_pulse};

    const LANES: usize = 64;
    /// What one step of the correlator reads.
    const SPAN: usize = LANES + 2 * (PREAMBLE.len() - 1);
    const BLOCK: usize = 1 << 12;
    /// Samples from the first symbol to the last one a header needs.
    const HEAD: usize = SAMPLES * PAYLOAD_AT / 2;
    /// A peak has to be the highest within this many samples.
    const NEAR: usize = 3;
    /// White noise fits the preamble this well about once in 10,000 positions. Lower bars found no more packets,
    /// because a weaker packet loses its header anyway.
    const BAR: f32 = 0.138;

    /// How a packet reaches the receiver.
    #[derive(Clone, Copy, Debug)]
    pub struct Burst {
        /// Where the first symbol peaks, in samples. Needs no whole number.
        pub at: f64,
        /// In turns.
        pub phase: f64,
        pub strength: f64,
    }

    /// Adds symbols `from..to` of a stream to a recording, which is silent wherever nothing is sent.
    pub fn add_burst(recording: &mut [f32], (sent, from, to): (&Stream, usize, usize), burst: Burst) {
        let taps = late_pulse(burst.at - burst.at.floor());
        let (sin, cos) = (core::f64::consts::TAU * burst.phase).sin_cos();
        let size = burst.strength * f64::from(LEVEL);
        let bit = |i: usize| if sent.bytes()[i / 8] >> (i % 8) & 1 == 1 { -size } else { size };
        for symbol in from..to {
            let (real, imag) = (bit(2 * symbol), bit(2 * symbol + 1));
            let turned = [real * cos - imag * sin, real * sin + imag * cos];
            let first = burst.at.floor() as usize + SAMPLES * (symbol - from) + 1;
            for (at, tap) in (first..).zip(taps) {
                let place = (at > TAPS / 2).then(|| recording.get_mut(2 * (at - TAPS / 2 - 1)..)).flatten();
                if let Some([a, b, ..]) = place {
                    *a += (turned[0] * tap) as f32;
                    *b += (turned[1] * tap) as f32;
                }
            }
        }
    }

    const SIGNS: [f32; PREAMBLE.len()] = {
        let (mut out, mut i) = ([1.0; PREAMBLE.len()], 0);
        while i < out.len() {
            if PREAMBLE[i] == b'1' {
                out[i] = -1.0;
            }
            i += 1;
        }
        out
    };

    #[inline(always)]
    #[expect(clippy::inline_always, reason = "must inline into the target_feature copy")]
    fn correlate_with(rail: &[f32], out: &mut [f32]) {
        for (i, out) in out.chunks_mut(LANES).enumerate() {
            let mut sum = [0.0; LANES];
            let mut padded = [0.0; SPAN];
            let rest = &rail[LANES * i..];
            let span = rest.first_chunk().unwrap_or_else(|| {
                padded[..rest.len()].copy_from_slice(rest);
                &padded
            });
            for (k, sign) in SIGNS.iter().enumerate() {
                let Some(view) = span[2 * k..].first_chunk::<LANES>() else { continue };
                for (sum, value) in sum.iter_mut().zip(view) {
                    *sum += sign * value;
                }
            }
            out.copy_from_slice(&sum[..out.len()]);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    fn correlate_fast(rail: &[f32], out: &mut [f32]) {
        correlate_with(rail, out);
    }

    fn correlate(rail: &[f32], out: &mut [f32]) {
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            // SAFETY: both features were just detected.
            unsafe { correlate_fast(rail, out) };
            return;
        }
        correlate_with(rail, out);
    }

    /// How well the preamble fits at each of the first `count` symbols: the share of the energy it explains, whatever
    /// the phase and strength. White noise beats `x` with chance `(1 - x)^62`.
    ///
    /// # Panics
    /// If the rail is shorter than `count` symbols and a preamble.
    #[must_use]
    pub fn fits(rail: &[f32], count: usize) -> Vec<f32> {
        let mut sums = vec![0.0; 2 * count];
        correlate(rail, &mut sums);
        let power: Vec<f32> = rail.as_chunks::<2>().0[..count + SIGNS.len()].iter().map(|[a, b]| a * a + b * b).collect();
        let mut energy = power[..SIGNS.len()].iter().map(|&p| f64::from(p)).sum::<f64>();
        let ends = power.iter().zip(&power[SIGNS.len()..]);
        let fit = |([real, imag], (old, new)): (&[f32; 2], (&f32, &f32))| {
            let fit = (real * real + imag * imag) / (SIGNS.len() as f32 * energy as f32).max(1e-30);
            energy += f64::from(*new) - f64::from(*old);
            fit
        };
        sums.as_chunks().0.iter().zip(ends).map(fit).collect()
    }

    #[derive(Clone, Copy, Debug)]
    struct Peak {
        at: usize,
        late: f32,
    }

    /// Finds packets in a stream of samples, whatever their timing, phase and strength.
    struct Listener {
        filters: [Matched; SAMPLES],
        raw: Vec<f32>,
        /// The filtered signal, one rail for each sample phase. Entry 0 is sample `base`.
        rails: [Vec<f32>; SAMPLES],
        base: usize,
        searched: usize,
        waiting: Vec<(Peak, Header)>,
        line: Vec<f32>,
        starts: Vec<usize>,
        places: Vec<f64>,
    }

    impl Listener {
        fn new() -> Self {
            Self {
                filters: core::array::from_fn(|_| Matched::new()),
                raw: Vec::new(),
                rails: core::array::from_fn(|_| vec![0.0; 2 * NEAR]),
                base: 0,
                searched: SAMPLES * NEAR,
                waiting: Vec::new(),
                line: Vec::new(),
                starts: Vec::new(),
                places: Vec::new(),
            }
        }

        const fn end(&self) -> usize {
            self.base + SAMPLES * (self.rails[0].len() / 2)
        }

        /// `count` symbols from a peak on, interpolated to its exact time.
        fn symbols(&self, peak: Peak, count: usize) -> Vec<f32> {
            let (at, t) = if peak.late < 0.0 { (peak.at - 1, peak.late + 1.0) } else { (peak.at, peak.late) };
            let weights = [-t * (t - 1.0) * (t - 2.0) / 6.0, (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0, -(t + 1.0) * t * (t - 2.0) / 2.0, (t + 1.0) * t * (t - 1.0) / 6.0];
            let mut out = vec![0.0; 2 * count];
            for (at, weight) in (at - 1 - self.base..).zip(weights) {
                let rail = &self.rails[at % SAMPLES][2 * (at / SAMPLES)..][..2 * count];
                for (out, value) in out.iter_mut().zip(rail) {
                    *out += weight * value;
                }
            }
            out
        }

        fn scores(&self, from: usize, to: usize) -> Vec<f32> {
            let mut out = vec![0.0; to - from];
            for (phase, at) in (from - self.base..to - self.base).take(SAMPLES).enumerate() {
                let fits = fits(&self.rails[at % SAMPLES][2 * (at / SAMPLES)..], (to - from - phase).div_ceil(SAMPLES));
                out[phase..].iter_mut().step_by(SAMPLES).zip(fits).for_each(|(out, fit)| *out = fit);
            }
            out
        }

        fn search(&mut self, receiver: &mut Receiver) {
            let (from, to) = (self.searched, self.end().saturating_sub(HEAD + SAMPLES * NEAR));
            if to <= from {
                return;
            }
            let scores = self.scores(from - NEAR, to + NEAR);
            self.searched = to;
            let picked = (NEAR..scores.len() - NEAR).filter(|&i| scores[i] > BAR && scores[i - NEAR..=i + NEAR].iter().all(|&s| s <= scores[i]));
            let peaks: Vec<Peak> = picked.map(|i| {
                let [a, b, c] = [scores[i - 1], scores[i], scores[i + 1]].map(f32::sqrt);
                let late = (0.5 * (a - c) / (a - 2.0 * b + c)).clamp(-0.5, 0.5);
                Peak { at: i + from - NEAR, late: if late.is_finite() { late } else { 0.0 } }
            }).collect();
            let mut heads = Vec::with_capacity(peaks.len() * PAYLOAD_AT);
            for &peak in &peaks {
                let mut head = self.symbols(peak, PAYLOAD_AT / 2);
                straighten(&mut head, SIGNS.map(|s| [s, s]).into_iter().flatten().collect::<Vec<_>>().into_iter());
                heads.extend(head);
            }
            let starts: Vec<usize> = (0..peaks.len()).map(|i| i * PAYLOAD_AT / 2).collect();
            for (peak, header) in peaks.into_iter().zip(receiver.headers(&heads, &starts)) {
                let Ok(header) = header else { continue };
                self.waiting.push((peak, header));
            }
        }

        /// Times a peak again with every symbol a good header makes known, not only the preamble.
        fn sharpen(&self, mut peak: Peak, signs: &[f32; PAYLOAD_AT]) -> Peak {
            let [a, b, c] = [peak.at - 1, peak.at, peak.at + 1].map(|at| {
                let [real, imag] = against(&self.symbols(Peak { at, ..peak }, PAYLOAD_AT / 2), signs.iter().copied());
                real.hypot(imag)
            });
            let more = 0.5 * (a - c) / (a - 2.0 * b + c);
            if more.abs() < 1.0 {
                peak.late += more;
                if peak.late > 0.5 {
                    (peak.at, peak.late) = (peak.at + 1, peak.late - 1.0);
                } else if peak.late < -0.5 {
                    (peak.at, peak.late) = (peak.at - 1, peak.late + 1.0);
                }
            }
            peak
        }

        fn collect(&mut self) {
            let (end, searched) = (self.end(), self.searched);
            let ready = |(peak, header): &(Peak, Header)| peak.at + SAMPLES * (header.symbols() + 2) <= end && peak.at + HEAD <= searched;
            for (peak, header) in self.waiting.extract_if(.., |one| ready(one)).collect::<Vec<_>>() {
                let signs = known(header);
                let peak = self.sharpen(peak, &signs);
                let mut all = self.symbols(peak, header.symbols());
                straighten(&mut all, signs.into_iter());
                // The preamble's phase is a few degrees off. The payload's own signs, right or not, pull it closer.
                let [real, imag] = against(&all, signs.into_iter().chain(all[PAYLOAD_AT..].iter().map(|v| v.signum())));
                let size = real.hypot(imag).max(1e-30);
                turn(&mut all, [real / size, imag / size]);
                self.starts.push(self.line.len() / 2);
                self.places.push(peak.at as f64 + f64::from(peak.late) - (SAMPLES * (DELAY / 2 + NEAR)) as f64);
                self.line.extend(all);
            }
            let oldest = self.waiting.iter().map(|w| w.0.at).fold(self.searched, usize::min);
            let drop = (oldest - self.base) / SAMPLES - NEAR.min((oldest - self.base) / SAMPLES);
            self.base += SAMPLES * drop;
            for rail in &mut self.rails {
                rail.drain(..2 * drop);
            }
        }

        fn hear(&mut self, samples: &[f32], receiver: &mut Receiver) {
            for part in samples.as_chunks::<2>().0.as_flattened().chunks(2 * BLOCK) {
                self.raw.extend(part.iter().map(|v| if v.is_finite() { v.clamp(-1e6, 1e6) } else { 0.0 }));
                let whole = (self.raw.len() / 2).saturating_sub(SAMPLES - 1) / SAMPLES;
                for (phase, (filter, rail)) in self.filters.iter_mut().zip(&mut self.rails).enumerate() {
                    let old = rail.len();
                    rail.resize(old + 2 * whole, 0.0);
                    filter.receive(&self.raw[2 * phase..][..2 * SAMPLES * whole], &mut rail[old..]);
                }
                self.raw.drain(..2 * SAMPLES * whole);
                self.search(receiver);
                self.collect();
            }
        }

        /// Hears what is still inside the filters when the recording ends.
        fn finish(&mut self, receiver: &mut Receiver) {
            self.hear(&[0.0; 2 * (TAPS + SAMPLES * (NEAR + 2))], receiver);
            self.hear(&[0.0; 4 * HEAD], receiver);
        }
    }

    /// How far the symbols lie along the known signs, and at a right angle to them.
    fn against(symbols: &[f32], mut signs: impl Iterator<Item = f32>) -> [f32; 2] {
        let mut sum = [0.0; 2];
        for [a, b] in symbols.as_chunks::<2>().0 {
            let (Some(x), Some(y)) = (signs.next(), signs.next()) else { break };
            sum = [sum[0] + a * x + b * y, sum[1] + b * x - a * y];
        }
        sum
    }

    fn turn(symbols: &mut [f32], [real, imag]: [f32; 2]) {
        for [a, b] in symbols.as_chunks_mut::<2>().0 {
            (*a, *b) = (*a * real + *b * imag, *b * real - *a * imag);
        }
    }

    /// Divides by the strength and phase measured on the symbols whose signs are known.
    fn straighten(symbols: &mut [f32], signs: impl ExactSizeIterator<Item = f32>) {
        let count = signs.len().min(symbols.len()) as f32 * LEVEL;
        let [real, imag] = against(symbols, signs);
        let size = (real * real + imag * imag) / count;
        turn(symbols, [real / size, imag / size]);
    }

    /// Receives a whole recording. Returns where each packet was found, in samples, and what became of it.
    pub fn listen(receiver: &mut Receiver, recording: &[f32]) -> Vec<(f64, Result<Header, Lost>)> {
        let mut listener = Listener::new();
        listener.hear(recording, receiver);
        listener.finish(receiver);
        let results = receiver.receive_all(&listener.line, &listener.starts);
        listener.places.into_iter().zip(results).collect()
    }
}

pub mod choose {
    #![expect(clippy::cast_precision_loss, reason = "tiles, bytes and symbols stay far below 2^53")]
    #![expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a packet's length is small and positive")]
    #![expect(clippy::suboptimal_flops, reason = "plain formulas read better, and this runs once per picture")]
    use crate::codec::{Layer, Packet, Picture, SPARE_BITS, STEPS, Sender, TILE};
    use crate::coding::Rate;
    use crate::image::Image;
    use crate::packet::{Code, Header, LONGEST, MOST, PAYLOAD_AT, Plan, Sent, send};
    use crate::rng::Rng;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SIZES: [u16; 5] = [1, 2, 4, 8, 16];
    const MIDDLING: u8 = 6;
    /// Every kind of protection on offer: each rate, sent one to three times.
    const CODES: [Code; 15] = {
        let (mut out, mut i) = ([Code::once(Rate::Half); 15], 0);
        while i < 15 {
            out[i] = Code { rate: Rate::ALL[i / 3], copies: 1 + i as u8 % 3 };
            i += 1;
        }
        out
    };
    const HOLES: [f64; 4] = [0.125, 0.25, 0.5, 1.0];
    /// Fitted to simulated losses: a packet fails with chance `1 - exp(-exp(a + b x + c x^2))`, `x` dB above `BASES`.
    /// Each of a, b and c is a parabola in `ln(bytes / 64)`. `check` compares this with the decoder.
    const LOSSES: [[[f64; 3]; 3]; 5] = [
        [[-4.53592, -1.11837, -0.26035], [-4.64366, -1.83783, -0.27474], [-0.80589, -0.42547, -0.07093]],
        [[-2.09819, -0.10059, -0.11729], [-3.61714, -1.35905, -0.21627], [-0.69474, -0.3754, -0.06782]],
        [[-1.623, -0.01787, -0.15009], [-3.36886, -1.3231, -0.2338], [-0.64898, -0.36406, -0.06865]],
        [[-1.44315, 0.23483, -0.09066], [-3.28366, -1.06313, -0.13381], [-0.64465, -0.30952, -0.0446]],
        [[-1.57913, 0.46808, -0.08665], [-3.1245, -0.92289, -0.13253], [-0.59069, -0.28575, -0.04618]],
    ];
    const BASES: [f64; 5] = [-2.6, -0.5, 1.1, 3.0, 5.1];

    /// The chance that the decoder gets a codeword of `bytes` bytes wrong at `db` of Es/N0. Needs at least 6 bytes.
    #[must_use]
    pub fn loss(rate: Rate, bytes: usize, db: f64) -> f64 {
        let (x, long) = (db - BASES[rate as usize], (bytes as f64 / 64.0).ln());
        let [a, b, c] = LOSSES[rate as usize].map(|[a, b, c]| a + long * (b + long * c));
        // The parabola turns around where everything is lost anyway.
        if 2.0 * c * x > -b { 1.0 } else { -(-(a + x * (b + x * c)).exp()).exp_m1() }
    }

    /// 64 equally likely strengths, in dB, of a signal that fades (Rayleigh) around `db`.
    #[must_use]
    pub fn fades(db: f64) -> Vec<f64> {
        (0..64).map(|i| db + 10.0 * (-(1.0 - (f64::from(i) + 0.5) / 64.0).ln()).log10()).collect()
    }

    /// The signal strengths, in dB, that copies whose headers arrive can add up to, with the chance of each.
    /// Every copy gets one of `fades`, all equally likely.
    #[must_use]
    pub fn strengths(fades: &[f64], copies: u8) -> Vec<(f64, f64)> {
        const FINE: f64 = 8.0;
        let share = 1.0 / fades.len() as f64;
        let mut all = vec![(f64::NEG_INFINITY, 1.0)];
        for copy in 0..copies {
            let mut next = Vec::with_capacity(all.len() * (fades.len() + 1));
            for &(so_far, chance) in &all {
                for &db in fades {
                    let heard = 1.0 - loss(Rate::TwoNinths, 6, db);
                    let sum = if so_far < -99.0 { db } else { 10.0 * (10f64.powf(so_far / 10.0) + 10f64.powf(db / 10.0)).log10() };
                    next.push((so_far, chance * share * (1.0 - heard)));
                    next.push((sum, chance * share * heard));
                }
            }
            if copy > 0 {
                for (db, _) in &mut next {
                    *db = (*db * FINE).round() / FINE;
                }
            }
            next.sort_by(|a, b| a.0.total_cmp(&b.0));
            next.dedup_by(|b, a| a.0.total_cmp(&b.0).is_eq() && { a.1 += b.1; true });
            all = next;
        }
        all.retain(|n| n.1 > 1e-12);
        all
    }

    /// What the sender knows about the noise, as Es/N0 in dB.
    #[derive(Clone, Copy, Debug)]
    pub enum Air<'a> {
        Known(f64),
        /// Every packet fades by itself (Rayleigh) around this mean.
        Fading(f64),
        /// One of these, equally likely, for the whole picture.
        Unsure(&'a [f64]),
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Protection {
        /// One code and one packet size for everything.
        Flat,
        /// One code for everything: the same rate and the same number of copies.
        Equal,
        /// Two codes shared out the same way in every layer, whatever it's worth.
        Mixed,
        /// Each layer gets its own code.
        Unequal,
    }

    #[derive(Clone, Copy)]
    struct Choice {
        air: f64,
        error: f64,
        tiles: u16,
        codes: [Code; 4],
        step: u8,
    }

    /// The share of tiles lost, and the damage if holes were as common as each entry of `HOLES`.
    #[derive(Clone, Copy, Default)]
    struct Harm {
        share: f64,
        at: [f64; 4],
    }

    impl Harm {
        fn plus(&self, chance: f64, more: &Self) -> Self {
            Self { share: self.share + chance * more.share, at: [0, 1, 2, 3].map(|i| self.at[i] + chance * more.at[i]) }
        }

        fn total(&self) -> f64 {
            let i = HOLES[1..3].iter().filter(|&&h| self.share > h).count();
            let along = ((self.share - HOLES[i]) / (HOLES[i + 1] - HOLES[i])).max(0.0);
            self.at[i] + along * (self.at[i + 1] - self.at[i])
        }
    }

    /// Each tile's part of the mean square error.
    fn by_tile(image: &Image, got: &Image) -> Vec<f64> {
        let (width, across) = (image.width(), image.width().div_ceil(TILE));
        let mut out = vec![0u32; across * image.height().div_ceil(TILE)];
        for (y, (a, b)) in image.pixels().chunks(width).zip(got.pixels().chunks(width)).enumerate() {
            for (out, (a, b)) in out[y / TILE * across..].iter_mut().zip(a.chunks(TILE).zip(b.chunks(TILE))) {
                *out += a.iter().zip(b).map(|(&a, &b)| u32::from(a.abs_diff(b)).pow(2)).sum::<u32>();
            }
        }
        out.into_iter().map(|sum| f64::from(sum) / image.pixels().len() as f64).collect()
    }

    /// Runs every job on all cores and returns the results in order.
    pub fn on_all_cores<T: Send>(jobs: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
        let (next, work) = (AtomicUsize::new(0), &work);
        let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..std::thread::available_parallelism().map_or(1, usize::from).min(jobs))
                .map(|_| {
                    scope.spawn(|| {
                        let take = || Some(next.fetch_add(1, Ordering::Relaxed)).filter(|&job| job < jobs);
                        core::iter::from_fn(take).map(|job| (job, work(job))).collect::<Vec<_>>()
                    })
                })
                .collect();
            threads.into_iter().flat_map(|thread| thread.join().unwrap_or_default()).collect()
        });
        done.sort_unstable_by_key(|&(job, _)| job);
        done.into_iter().map(|(_, result)| result).collect()
    }

    /// One picture, measured once: how long every tile is and how much every layer helps at each step.
    pub struct Study {
        picture: Picture,
        pixels: f64,
        blank: Vec<f64>,
        bytes: [Vec<Vec<f64>>; 3],
        shared: [Vec<f64>; 3],
        errors: [Vec<Vec<f64>>; 3],
        /// Without spares, then with them.
        holes: [[Vec<f64>; 3]; 2],
    }

    impl Study {
        /// `None` if the picture is empty or has more tiles than a header can number.
        #[must_use]
        pub fn new(image: &Image) -> Option<Self> {
            if image.width().div_ceil(TILE) * image.height().div_ceil(TILE) > MOST {
                return None;
            }
            let mut sender = Sender::new(image)?;
            let tiles = sender.picture().tiles();
            let error = |picture: &Picture| Some(by_tile(image, &picture.image()?));
            let blank = error(sender.picture())?;
            let all: Vec<usize> = (0..tiles).collect();
            let (mut bytes, mut shared, mut errors) = ([const { Vec::new() }; 3], [const { Vec::new() }; 3], [const { Vec::new() }; 3]);
            for (i, layer) in Layer::ALL.into_iter().enumerate() {
                let measured = on_all_cores(STEPS.into(), |step| {
                    let (mut sender, step, mut out) = (sender.clone(), step as u8, Vec::new());
                    let mut pack = |tiles: &[usize]| {
                        out.clear();
                        sender.pack(&Packet { layer, step, tiles }, &mut out).map(|()| out.len() as f64)
                    };
                    let apart = tiles.div_ceil(4);
                    let fours = (0..apart).map(|first| pack(&all.iter().copied().skip(first).step_by(apart).collect::<Vec<_>>())).sum::<Option<f64>>()?;
                    let alone = all.chunks(1).map(&mut pack).collect::<Option<Vec<f64>>>()?;
                    let shared = (alone.iter().sum::<f64>() - fours) / (tiles - apart).max(1) as f64;
                    Some((alone, shared, error(sender.picture())?))
                });
                for one in measured {
                    let (alone, share, error) = one?;
                    bytes[i].push(alone);
                    shared[i].push(share);
                    errors[i].push(error);
                }
                sender.pack(&Packet { layer, step: MIDDLING, tiles: &all }, &mut Vec::new())?;
            }
            let (mut order, mut r) = (all, Rng::new(6, 6));
            (1..tiles).for_each(|i| order.swap(i, r.below(i + 1)));
            let whole = error(sender.picture())?;
            let plain = sender.picture().clone();
            sender.spare = true;
            sender.pack(&Packet { layer: Layer::Base, step: MIDDLING, tiles: &order }, &mut Vec::new())?;
            let parts: Vec<(usize, usize)> = [8, 4, 2].into_iter().flat_map(|share| (0..share).map(move |part| (share, part))).collect();
            let torn = on_all_cores(2 * parts.len(), |job| {
                let (share, part) = parts[job / 2];
                let mut torn = [&plain, sender.picture()][job % 2].clone();
                order.iter().skip(part).step_by(share).for_each(|&tile| torn.forget(Layer::Base, tile));
                error(&torn)
            });
            let mut holes = [(); 2].map(|()| [(); 3].map(|()| vec![0.0; tiles]));
            for (job, torn) in torn.into_iter().enumerate() {
                let (share, part) = parts[job / 2];
                let (hole, torn) = (&mut holes[job % 2][3 - share.ilog2() as usize], torn?);
                order.iter().skip(part).step_by(share).for_each(|&tile| hole[tile] = torn[tile] - whole[tile]);
            }
            let pixels = image.pixels().len() as f64;
            Some(Self { picture: sender.picture().clone(), pixels, blank, bytes, shared, errors, holes })
        }

        fn choices(&self, (layer, spares): (Layer, bool), losses: &[Vec<[f64; CODES.len()]>], cycles: &[[usize; 4]]) -> Vec<Vec<Choice>> {
            let mut out = vec![vec![Choice { air: 0.0, error: 0.0, tiles: 0, codes: [CODES[0]; 4], step: 0 }]; cycles.len()];
            let (tiles, layer_at) = (self.picture.tiles(), layer as usize);
            let extra = if spares && layer == Layer::Base { f64::from(SPARE_BITS) / 8.0 } else { 0.0 };
            let mut group = Vec::new();
            for step in 0..STEPS {
                let at = usize::from(step);
                let (alone, shared, errors) = (&self.bytes[layer_at][at], self.shared[layer_at][at], &self.errors[layer_at][at]);
                let before = if layer_at == 0 { &self.blank } else { &self.errors[layer_at - 1][usize::from(MIDDLING)] };
                let gain = |tile: usize| before[tile] - errors[tile];
                // Neighbours can hide a hole in the base. With every tile lost there are none, and the layer did nothing.
                let harm = |tile: usize| match (layer, &self.holes[usize::from(spares)]) {
                    (Layer::Base, [a, b, c]) => [a[tile], b[tile], c[tile], gain(tile)],
                    _ => [gain(tile); 4],
                };
                let all = (0..tiles).map(gain).sum::<f64>();
                'size: for each in SIZES {
                    let mut air = [[0.0; CODES.len()]; 4];
                    let mut lost = vec![[[Harm::default(); CODES.len()]; 4]; losses.len()];
                    for number in 0..tiles.div_ceil(each.into()) {
                        let Ok(place) = u16::try_from(number) else { return out };
                        let header = Header { layer, rate: Rate::Half, each, group: place, bytes: 0, step, image: 0 };
                        let _ = header.tiles(&self.picture, &mut group);
                        let bytes = group.iter().map(|&t| alone[t] + extra).sum::<f64>() - shared * (group.len() - 1) as f64;
                        let Some(bytes) = (0..=LONGEST).nth(bytes.round() as usize) else { continue 'size };
                        let share = group.len() as f64 / tiles as f64;
                        let harm = group.iter().fold(Harm::default(), |sum, &tile| sum.plus(1.0, &Harm { share: 0.0, at: harm(tile) }));
                        for (i, Code { rate, copies }) in CODES.into_iter().enumerate() {
                            let symbols = PAYLOAD_AT / 2 + rate.coded_bits(bytes + 2) / 2;
                            air[number % 4][i] += f64::from(copies) * symbols as f64 / self.pixels;
                            for (lost, losses) in lost.iter_mut().zip(losses) {
                                let lost = &mut lost[number % 4][i];
                                *lost = lost.plus(losses[bytes][i], &Harm { share, ..harm });
                            }
                        }
                    }
                    for (out, &cycle) in out.iter_mut().zip(cycles) {
                        let turns = || cycle.into_iter().enumerate();
                        let hurt = lost.iter().map(|lost| turns().fold(Harm::default(), |sum, (i, code)| sum.plus(1.0, &lost[i][code])).total());
                        let error = hurt.sum::<f64>() / losses.len() as f64 - all;
                        out.push(Choice { air: turns().map(|(i, code)| air[i][code]).sum(), error, tiles: each, codes: cycle.map(|code| CODES[code]), step });
                    }
                }
            }
            out
        }

        /// The plan with the least expected error that fits in `budget` symbols per pixel.
        #[must_use]
        pub fn plan(&self, air: Air<'_>, budget: f64, protection: Protection) -> Plan {
            let table = |fades: &[f64]| {
                let by_copies = [1, 2, 3].map(|copies| strengths(fades, copies));
                let chance = |Code { rate, copies }: Code, bytes: usize| {
                    by_copies[usize::from(copies) - 1].iter().map(|&(db, chance)| chance * loss(rate, (bytes + 2).max(6), db)).sum::<f64>()
                };
                (0..=LONGEST).map(|bytes| CODES.map(|code| chance(code, bytes))).collect::<Vec<_>>()
            };
            let losses = match air {
                Air::Known(db) => vec![table(&[db])],
                Air::Unsure(all) => all.iter().map(|&db| table(&[db])).collect(),
                Air::Fading(db) => vec![table(&fades(db))],
            };
            let mut cycles: Vec<[usize; 4]> = (0..CODES.len()).map(|code| [code; 4]).collect();
            if protection == Protection::Mixed {
                for a in 0..CODES.len() {
                    cycles.extend((a + 1..CODES.len()).flat_map(|b| [[a, b, b, b], [a, b, a, b], [a, a, b, a]]));
                }
            }
            // On a steady link packets hardly ever get lost, so spares would only take up room.
            let spare = matches!(air, Air::Fading(_));
            let mut options = Layer::ALL.map(|layer| self.choices((layer, spare), &losses, &cycles));
            if protection == Protection::Unequal {
                options = options.map(|all| vec![all.concat()]);
            }
            if protection == Protection::Flat {
                let of_size = |all: &[Choice], size| all.iter().filter(|c| c.tiles == 0 || c.tiles == size).copied().collect();
                options = options.map(|all| all.iter().flat_map(|all| SIZES.map(|size| of_size(all, size))).collect());
            }
            let options = options.map(|all| all.into_iter().map(front).collect::<Vec<_>>());
            // Sending has to beat silence by more than rounding.
            let (mut least, mut best) = (-1e-6, [options[0][0][0]; 3]);
            for ((base, middle), fine) in options[0].iter().zip(&options[1]).zip(&options[2]) {
                for &a in base.iter().filter(|a| a.tiles > 0) {
                    for &b in middle.iter().take_while(|b| a.air + b.air <= budget) {
                        let c = fine[fine.partition_point(|c| a.air + b.air + c.air <= budget).max(1) - 1];
                        if a.error + b.error + c.error < least {
                            (least, best) = (a.error + b.error + c.error, [a, b, c]);
                        }
                    }
                }
            }
            Plan { tiles: best.map(|c| c.tiles), codes: best.map(|c| c.codes), steps: best.map(|c| c.step), spare }
        }

        /// Plans and sends the picture, planning again with less room until the real packets fit the budget.
        #[must_use]
        pub fn send(&self, image: &Image, (air, budget): (Air<'_>, f64), protection: Protection) -> Option<(Plan, Sent)> {
            let mut room = budget;
            loop {
                let plan = self.plan(air, room, protection);
                let sent = send(image, 0, &plan)?;
                let over = sent.stream.len() as f64 / 2.0 / self.pixels - budget;
                if over <= 0.0 {
                    return Some((plan, sent));
                }
                room -= over;
            }
        }
    }

    /// Drops every choice that costs more than a better one.
    fn front(mut all: Vec<Choice>) -> Vec<Choice> {
        all.sort_by(|a, b| a.air.total_cmp(&b.air).then(a.error.total_cmp(&b.error)));
        let mut least = f64::INFINITY;
        all.retain(|c| c.error < least && { least = c.error; true });
        all
    }
}

pub mod sha256 {
    use std::fmt::Write as _;

    const K: [u32; 64] = [
        0x428a_2f98, 0x7137_4491, 0xb5c0_fbcf, 0xe9b5_dba5, 0x3956_c25b, 0x59f1_11f1, 0x923f_82a4, 0xab1c_5ed5,
        0xd807_aa98, 0x1283_5b01, 0x2431_85be, 0x550c_7dc3, 0x72be_5d74, 0x80de_b1fe, 0x9bdc_06a7, 0xc19b_f174,
        0xe49b_69c1, 0xefbe_4786, 0x0fc1_9dc6, 0x240c_a1cc, 0x2de9_2c6f, 0x4a74_84aa, 0x5cb0_a9dc, 0x76f9_88da,
        0x983e_5152, 0xa831_c66d, 0xb003_27c8, 0xbf59_7fc7, 0xc6e0_0bf3, 0xd5a7_9147, 0x06ca_6351, 0x1429_2967,
        0x27b7_0a85, 0x2e1b_2138, 0x4d2c_6dfc, 0x5338_0d13, 0x650a_7354, 0x766a_0abb, 0x81c2_c92e, 0x9272_2c85,
        0xa2bf_e8a1, 0xa81a_664b, 0xc24b_8b70, 0xc76c_51a3, 0xd192_e819, 0xd699_0624, 0xf40e_3585, 0x106a_a070,
        0x19a4_c116, 0x1e37_6c08, 0x2748_774c, 0x34b0_bcb5, 0x391c_0cb3, 0x4ed8_aa4a, 0x5b9c_ca4f, 0x682e_6ff3,
        0x748f_82ee, 0x78a5_636f, 0x84c8_7814, 0x8cc7_0208, 0x90be_fffa, 0xa450_6ceb, 0xbef9_a3f7, 0xc671_78f2,
    ];

    #[derive(Clone, Debug)]
    pub struct Sha256 {
        state: [u32; 8],
        tail: [u8; 64],
        length: u64,
        wide: bool,
    }

    impl Default for Sha256 {
        fn default() -> Self {
            #[cfg(target_arch = "x86_64")]
            let wide = is_x86_feature_detected!("sha")
                && is_x86_feature_detected!("ssse3")
                && is_x86_feature_detected!("sse4.1");
            #[cfg(not(target_arch = "x86_64"))]
            let wide = false;
            Self { wide, ..Self::portable() }
        }
    }

    impl Sha256 {
        #[must_use]
        pub const fn portable() -> Self {
            Self {
                state: [
                    0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a, 0x510e_527f, 0x9b05_688c, 0x1f83_d9ab,
                    0x5be0_cd19,
                ],
                tail: [0; 64],
                length: 0,
                wide: false,
            }
        }
    }

    #[expect(clippy::many_single_char_names, reason = "names follow FIPS 180-4")]
    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (w, b) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *w = u32::from_be_bytes(*b);
        }
        for t in 16..64 {
            let (x, y) = (w[t - 15], w[t - 2]);
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
            let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
            w[t] = w[t - 16].wrapping_add(s0).wrapping_add(w[t - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for (k, w) in K.iter().zip(w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = h.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(*k).wrapping_add(w);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (s, v) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sha,sse2,ssse3,sse4.1")]
    fn compress_wide(state: &mut [u32; 8], blocks: &[[u8; 64]]) {
        use core::arch::x86_64::{
            _mm_add_epi32, _mm_alignr_epi8, _mm_blend_epi16, _mm_loadu_si128, _mm_set_epi8, _mm_setzero_si128,
            _mm_sha256msg1_epu32, _mm_sha256msg2_epu32, _mm_sha256rnds2_epu32, _mm_shuffle_epi8, _mm_shuffle_epi32,
            _mm_storeu_si128,
        };
        let swap = _mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3);
        let [low, high] = state.as_chunks_mut::<4>().0 else { return };
        // SAFETY: each half of the state is 16 readable bytes and loadu needs no alignment.
        let (abcd, efgh) =
            unsafe { (_mm_loadu_si128(low.as_ptr().cast()), _mm_loadu_si128(high.as_ptr().cast())) };
        let (cdab, hgfe) = (_mm_shuffle_epi32::<0xB1>(abcd), _mm_shuffle_epi32::<0x1B>(efgh));
        let mut abef = _mm_alignr_epi8::<8>(cdab, hgfe);
        let mut cdgh = _mm_blend_epi16::<0xF0>(hgfe, cdab);
        for block in blocks {
            let before = (abef, cdgh);
            let mut w = [_mm_setzero_si128(); 4];
            for (w, bytes) in w.iter_mut().zip(block.as_chunks::<16>().0) {
                // SAFETY: `bytes` is 16 readable bytes and loadu needs no alignment.
                *w = _mm_shuffle_epi8(unsafe { _mm_loadu_si128(bytes.as_ptr().cast()) }, swap);
            }
            for (i, k) in K.as_chunks::<4>().0.iter().enumerate() {
                // SAFETY: `k` is four u32, 16 readable bytes.
                let k = unsafe { _mm_loadu_si128(k.as_ptr().cast()) };
                let sum = _mm_add_epi32(w[i % 4], k);
                cdgh = _mm_sha256rnds2_epu32(cdgh, abef, sum);
                abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32::<0x0E>(sum));
                if i < 12 {
                    let (w1, w2, w3) = (w[(i + 1) % 4], w[(i + 2) % 4], w[(i + 3) % 4]);
                    let part = _mm_add_epi32(_mm_sha256msg1_epu32(w[i % 4], w1), _mm_alignr_epi8::<4>(w3, w2));
                    w[i % 4] = _mm_sha256msg2_epu32(part, w3);
                }
            }
            (abef, cdgh) = (_mm_add_epi32(abef, before.0), _mm_add_epi32(cdgh, before.1));
        }
        let (feba, dchg) = (_mm_shuffle_epi32::<0x1B>(abef), _mm_shuffle_epi32::<0xB1>(cdgh));
        // SAFETY: each half of the state is 16 writable bytes and storeu needs no alignment.
        unsafe {
            _mm_storeu_si128(low.as_mut_ptr().cast(), _mm_blend_epi16::<0xF0>(feba, dchg));
            _mm_storeu_si128(high.as_mut_ptr().cast(), _mm_alignr_epi8::<8>(dchg, feba));
        }
    }

    impl Sha256 {
        fn run(&mut self, blocks: &[[u8; 64]]) {
            #[cfg(target_arch = "x86_64")]
            if self.wide {
                // SAFETY: `wide` is private and only `default` sets it, after detecting the features.
                unsafe { compress_wide(&mut self.state, blocks) };
                return;
            }
            for block in blocks {
                compress(&mut self.state, block);
            }
        }

        pub fn update(&mut self, mut data: &[u8]) {
            let used = (self.length % 64) as usize;
            self.length = self.length.wrapping_add(data.len() as u64);
            if used > 0 {
                let take = data.len().min(64 - used);
                self.tail[used..used + take].copy_from_slice(&data[..take]);
                if used + take < 64 {
                    return;
                }
                let full = [self.tail];
                self.run(&full);
                data = &data[take..];
            }
            let (blocks, rest) = data.as_chunks::<64>();
            self.run(blocks);
            self.tail[..rest.len()].copy_from_slice(rest);
        }

        #[must_use]
        pub fn finish(mut self) -> String {
            let bits = self.length.wrapping_mul(8);
            let used = (self.length % 64) as usize;
            let mut end = [0u8; 128];
            end[..used].copy_from_slice(&self.tail[..used]);
            end[used] = 0x80;
            let size = if used < 56 { 64 } else { 128 };
            end[size - 8..size].copy_from_slice(&bits.to_be_bytes());
            self.run(end[..size].as_chunks::<64>().0);
            self.state.iter().fold(String::with_capacity(64), |mut out, word| {
                let _ = write!(out, "{word:08x}");
                out
            })
        }
    }

    #[must_use]
    pub fn hex(data: &[u8]) -> String {
        let mut h = Sha256::default();
        h.update(data);
        h.finish()
    }
}

pub mod fetch {
    use crate::sha256::Sha256;
    use std::fmt;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Read};
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const TRIES: usize = 6;

    #[cfg(windows)]
    const CURL: &str = r"C:\Windows\System32\curl.exe";
    #[cfg(not(windows))]
    const CURL: &str = "/usr/bin/curl";

    #[derive(Clone, Copy, Debug)]
    pub struct Item {
        pub set: &'static str,
        pub name: &'static str,
        pub url: &'static str,
        pub bytes: u64,
        pub sha256: &'static str,
    }

    #[derive(Debug)]
    pub struct Job<'a> {
        pub url: &'a str,
        pub part: &'a Path,
        pub limit: u64,
        pub resume: bool,
    }

    #[derive(Debug)]
    pub enum Failure {
        RangeRefused,
        Cut(String),
        Other(String),
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum Outcome {
        Present,
        Verified,
    }

    #[derive(Debug)]
    pub enum Error {
        Transfer(String),
        WrongSize { want: u64, got: u64 },
        WrongHash { want: String, got: String },
        Io(io::Error),
    }

    impl From<io::Error> for Error {
        fn from(e: io::Error) -> Self {
            Self::Io(e)
        }
    }

    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Transfer(why) => write!(f, "transfer failed: {why}; run again to continue"),
                Self::WrongSize { want, got } => write!(f, "wrong size: expected {want} bytes, got {got}"),
                Self::WrongHash { want, got } => write!(f, "wrong SHA-256:\n    expected {want}\n    got      {got}"),
                Self::Io(e) => write!(f, "file error: {e}"),
            }
        }
    }

    impl std::error::Error for Error {}

    fn safe_name(name: &str) -> bool {
        const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
        let stem = name.split('.').next().unwrap_or("");
        let device = RESERVED.contains(&stem)
            || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")));
        let extension = name.rsplit('.').next().unwrap_or("");
        !device
            && !stem.is_empty()
            && !extension.is_empty()
            && extension != "part"
            && name.len() <= 64
            && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
    }

    /// # Errors
    /// Describes the first row that is unsafe or duplicated.
    pub fn validate(items: &[Item]) -> Result<(), String> {
        for (i, item) in items.iter().enumerate() {
            let hex = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            let fault = if !safe_name(item.set) || !safe_name(item.name) {
                "unsafe name"
            } else if !item.url.starts_with("https://") {
                "not HTTPS"
            } else if item.bytes == 0 {
                "zero size"
            } else if !hex(item.sha256) {
                "malformed hash"
            } else if items[..i].iter().any(|o| o.set == item.set && o.name == item.name) {
                "duplicate"
            } else {
                continue;
            };
            return Err(format!("{}/{}: {fault}", item.set, item.name));
        }
        Ok(())
    }

    /// # Errors
    /// Fails if the file cannot be read.
    pub fn hash_file(path: &Path) -> io::Result<(u64, String)> {
        let mut file = File::open(path)?;
        let mut hash = Sha256::default();
        let mut buffer = vec![0; 1 << 18];
        let mut total = 0;
        loop {
            match file.read(&mut buffer) {
                Ok(0) => return Ok((total, hash.finish())),
                Ok(n) => {
                    hash.update(&buffer[..n]);
                    total += n as u64;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }

    fn discard(path: &Path) -> io::Result<()> {
        match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    fn inspect(item: &Item, path: &Path) -> Result<(), Error> {
        let (got, sha256) = hash_file(path)?;
        if got != item.bytes {
            Err(Error::WrongSize { want: item.bytes, got })
        } else if sha256 != item.sha256 {
            Err(Error::WrongHash { want: item.sha256.to_owned(), got: sha256 })
        } else {
            Ok(())
        }
    }

    /// # Errors
    /// Fails without touching the final name if the transfer, size or hash is wrong.
    pub fn fetch_one(
        item: &Item,
        dir: &Path,
        get: &mut dyn FnMut(&Job<'_>) -> Result<(), Failure>,
    ) -> Result<Outcome, Error> {
        let done = dir.join(item.name);
        if done.is_file() {
            match inspect(item, &done) {
                Ok(()) => return Ok(Outcome::Present),
                Err(Error::Io(e)) => return Err(e.into()),
                Err(_) => {}
            }
        }
        fs::create_dir_all(dir)?;
        let part = dir.join(format!("{}.part", item.name));
        let mut last = Error::Transfer("no attempt was made".into());
        for _ in 0..TRIES {
            let have = fs::metadata(&part).map_or(0, |m| m.len());
            let resume = have > 0 && have <= item.bytes;
            if !resume {
                discard(&part)?;
            }
            if !resume || item.bytes != have {
                match get(&Job { url: item.url, part: &part, limit: item.bytes, resume }) {
                    Ok(()) => {}
                    Err(Failure::RangeRefused) => {
                        discard(&part)?;
                        last = Error::Transfer("server refused to resume".into());
                        continue;
                    }
                    Err(Failure::Cut(why)) => {
                        last = Error::Transfer(why);
                        continue;
                    }
                    Err(Failure::Other(why)) => return Err(Error::Transfer(why)),
                }
            }
            match inspect(item, &part) {
                Ok(()) => {
                    OpenOptions::new().write(true).open(&part)?.sync_all()?;
                    fs::rename(&part, &done)?;
                    return Ok(Outcome::Verified);
                }
                Err(Error::Io(e)) => return Err(e.into()),
                Err(e) => {
                    discard(&part)?;
                    if !resume {
                        return Err(e);
                    }
                    last = e;
                }
            }
        }
        Err(last)
    }

    pub struct Batch<'a> {
        pub workers: usize,
        pub get: &'a (dyn Fn(&Job<'_>) -> Result<(), Failure> + Sync),
    }

    pub fn fetch_all(
        items: &[&Item],
        root: &Path,
        batch: &Batch<'_>,
        report: &(dyn Fn(&Item, Result<Outcome, Error>) + Sync),
    ) {
        let mut queue = items.to_vec();
        queue.sort_by_key(|i| core::cmp::Reverse(i.bytes));
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..batch.workers.clamp(1, queue.len().max(1)) {
                s.spawn(|| {
                    while let Some(item) = queue.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let mut get = |job: &Job<'_>| (batch.get)(job);
                        report(item, fetch_one(item, &root.join(item.set), &mut get));
                    }
                });
            }
        });
    }

    #[must_use]
    pub fn curl_command(job: &Job<'_>) -> Command {
        let mut command = Command::new(CURL);
        command.args(["-q", "--fail", "--location", "--max-redirs", "5"]);
        command.args(["--proto", "=https", "--proto-redir", "=https", "--tlsv1.2"]);
        command.args(["--connect-timeout", "15", "--speed-limit", "1000", "--speed-time", "30", "--retry", "4"]);
        command.args(["--silent", "--show-error", "--max-filesize", &job.limit.to_string()]);
        if job.resume {
            command.args(["--continue-at", "-"]);
        }
        command.arg("--output").arg(job.part).args(["--url", job.url]);
        command
    }

    /// # Errors
    /// Fails if curl cannot start or reports an error.
    pub fn run_curl(mut command: Command) -> Result<(), Failure> {
        let status = command
            .status()
            .map_err(|e| Failure::Other(format!("cannot start {CURL}: {e}")))?;
        match status.code() {
            Some(0) => Ok(()),
            Some(33 | 36) => Err(Failure::RangeRefused),
            Some(code @ (18 | 28 | 52 | 55 | 56 | 92)) => Err(Failure::Cut(format!("curl exit code {code}"))),
            Some(code) => Err(Failure::Other(format!("curl exit code {code}"))),
            None => Err(Failure::Other("curl was stopped".into())),
        }
    }
}
