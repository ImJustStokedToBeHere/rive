// pub type FixedPt = i64;

use std::cmp;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use num::Integer;

// use crate::ShortInt;

// use crate::jog::ShortInt;

#[derive(Clone, Copy, Default, PartialEq, PartialOrd, Eq, Ord)]
pub struct RandomRange<T: Integer + Copy> {
    lower_bound: T,
    upper_bound: T,
    clump_factor: T
}

impl<T: Integer + Copy> RandomRange<T> {
    pub fn from_details(low_bound: T, up_bound: T, clump_factor: T) -> Self {
        Self { lower_bound: low_bound,
               upper_bound: up_bound,
               clump_factor }
    }
    pub fn lower_bound(&self) -> T {
        self.lower_bound
    }
    pub fn upper_bound(&self) -> T {
        self.upper_bound
    }
    pub fn clump_factor(&self) -> T {
        self.clump_factor
    }
}

#[derive(Default, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum RngType {
    #[default]
    Plain = 0,
    Cosmetic = 1
}

const fn rot(x: u32, k: u32) -> u32 {
    x << k | x >> (32 - k)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RngCtx {
    a: u32,
    b: u32,
    c: u32,
    d: u32
}

impl RngCtx {
    fn from_seed(seed_val: u64) -> Self {
        let mut result = RngCtx { a: 0xF1EA5EED,
                                  b: seed_val as u32,
                                  c: seed_val as u32,
                                  d: seed_val as u32 };

        for i in 0..20 {
            let _ = result.update_val();
        }

        result
    }

    fn update_val(&mut self) -> u32 {
        let e = self.a - rot(self.b, 27);
        self.a = self.b ^ rot(self.c, 17);
        self.b = self.c + self.d;
        self.c = self.d + e;
        self.d = e + self.a;
        return self.d;
    }
}

#[derive(Clone)]
pub struct RandGen {
    ctx: [RngCtx; 2],
    kind: RngType,
    nums_gend: usize
}

impl RandGen {
    pub const RAND_MAX: u64 = u32::MAX as u64;

    pub fn get_ctx_clone(&self) -> [RngCtx; 2] {
        self.ctx.clone()
    }

    pub fn from_ctx(ctx: [RngCtx; 2], kind: RngType) -> Self {
        Self { ctx,
               kind,
               nums_gend: 0 }
    }

    pub fn from_seed(seed: Option<u64>) -> Self {
        let s: u64 = seed.unwrap_or_else(|| {
                             let now = SystemTime::now();
                             let dur = now.duration_since(SystemTime::UNIX_EPOCH).expect("tim sux");
                             dur.as_secs()
                         });

        Self { ctx: [RngCtx::from_seed(s), RngCtx::from_seed(s)],
               kind: RngType::Plain,
               nums_gend: 0 }
    }

    pub fn rand_clump(&mut self, range: &RandomRange<i16>) -> i16 {
        self.rand_clumped_range(range)
    }

    pub fn rand_clumped_range(&mut self, range: &RandomRange<i16>) -> i16 {
        if range.upper_bound <= range.lower_bound {
            return range.lower_bound;
        }

        if range.clump_factor <= 1 {
            return self.rand_range(range.lower_bound as u64, range.upper_bound as u64) as i16;
        }

        let mut total: i16 = 0;
        let num_sides: i16 = (range.upper_bound - range.lower_bound) / range.clump_factor;
        let mut i: i16 = 0;

        while i < (range.upper_bound - range.lower_bound) % range.clump_factor {
            total += self.rand_range(0, num_sides as u64 + 1) as i16;
            i += 1;
        }

        while i < range.clump_factor {
            total += self.rand_range(0, num_sides as u64) as i16;
            i += 1;
        }

        return total + range.lower_bound;
    }

    pub fn rand_range(&mut self, lb: u64, ub: u64) -> u64 {
        if ub <= lb {
            return lb;
        }

        let interval = ub - lb + 1;

        return lb + self.range(interval, self.kind);
    }

    pub fn rand_range_short(&mut self, lb: i16, ub: i16) -> i16 {
        self.rand_range(lb as u64, ub as u64) as i16
    }

    pub fn range(&mut self, n: u64, rng_ty: RngType) -> u64 {
        let div = Self::RAND_MAX as u64 / n;
        let mut rand_val: u64 = 0;

        loop {
            rand_val = self.ctx[rng_ty as usize].update_val() as u64 / div;

            if rand_val >= n {
                break;
            }
        }

        return rand_val;
    }

    pub fn rand_64(&mut self) -> u64 {
        if self.kind == RngType::Plain {
            self.nums_gend += 1;
        }

        let high: u64 = self.ctx[self.kind as usize].update_val() as u64;
        let low: u64 = self.ctx[self.kind as usize].update_val() as u64;

        return (high << 32) | low;
    }

    pub fn test_rand_percent(&mut self, k: u64) -> bool {
        return self.rand_range(0, 99) < clamp(k, 0, 100);
    }

    pub fn rand_percent(&mut self) -> u64 {
        self.rand_range(0, 100)
    }
}

pub fn clamp<T: Integer + Copy>(x: T, low: T, high: T) -> T {
    cmp::min(high, cmp::max(x, low))
}

pub const fn msb_pos(val: u64) -> i32 {
    if val == 0 {
        return 0;
    }

    let mut n = 0;
    let mut x = val;

    loop {
        n += 1;
        x >>= 1;

        if x > 0 {
            break;
        }
    }

    return n;
}

pub type FixedPt = i64;

pub const FIXED_PT_BASE: i64 = 16;
pub const FIXED_PT_FACTOR: i64 = 1i64 << FIXED_PT_BASE;

pub fn fixedpt_mult(lhs: FixedPt, rhs: FixedPt) -> FixedPt {
    lhs * rhs / FIXED_PT_FACTOR
}

pub fn fixedpt_div(lhs: FixedPt, rhs: FixedPt) -> FixedPt {
    lhs * FIXED_PT_FACTOR / rhs
}

pub fn fixedpt_round(n: FixedPt) -> FixedPt {
    let div: i64 = n / FIXED_PT_FACTOR;
    let rem: i64 = n % FIXED_PT_FACTOR;
    let sign: i32 = (n >= 0) as i32 - (n < 0) as i32;

    return if rem >= FIXED_PT_FACTOR / 2 || rem <= -FIXED_PT_FACTOR / 2 {
        div + (sign as i64)
    } else {
        div
    };
}

pub fn fixedpt_exp2(n: i32) -> FixedPt {
    if n >= 0 {
        FIXED_PT_FACTOR << n
    } else {
        FIXED_PT_FACTOR >> -n
    }
}

pub fn fixedpt_sqrt(u: FixedPt) -> FixedPt {
    const SQRTS: [FixedPt; 8 * 16] = [// values were computed by the code that follows
                                      0, 65536, 92682, 113511, 131073, 146543, 160529, 173392, 185363, 196608, 207243,
                                      217359, 227023, 236293, 245213, 253819, 262145, 270211, 278045, 285665, 293086,
                                      300323, 307391, 314299, 321059, 327680, 334169, 340535, 346784, 352923, 358955,
                                      364889, 370727, 376475, 382137, 387717, 393216, 398640, 403991, 409273, 414487,
                                      419635, 424721, 429749, 434717, 439629, 444487, 449293, 454047, 458752, 463409,
                                      468021, 472587, 477109, 481589, 486028, 490427, 494786, 499107, 503391, 507639,
                                      511853, 516031, 520175, 524289, 528369, 532417, 536435, 540423, 544383, 548313,
                                      552217, 556091, 559939, 563762, 567559, 571329, 575077, 578799, 582497, 586171,
                                      589824, 593453, 597061, 600647, 604213, 607755, 611279, 614783, 618265, 621729,
                                      625173, 628599, 632007, 635395, 638765, 642119, 645455, 648773, 652075, 655360,
                                      658629, 661881, 665117, 668339, 671545, 674735, 677909, 681071, 684215, 687347,
                                      690465, 693567, 696657, 699733, 702795, 705845, 708881, 711903, 714913, 717911,
                                      720896, 723869, 726829, 729779, 732715, 735639, 738553];

    if u < 0 {
        return -fixedpt_sqrt(-u);
    }

    if (u & (127i64 << FIXED_PT_BASE)) == u {
        return SQRTS[(u >> FIXED_PT_BASE) as usize];
    }

    let k: i32 = msb_pos(u as u64) - (FIXED_PT_BASE as i32);

    let mut x: FixedPt = 0;
    let mut fx: FixedPt;
    // Since 2^(k-1) <= u < 2^k, we have 2^(ceil(k/2)-1) <= sqrt(u) < 2^ceil(k/2).
    // First ineq. from sqrt(u) >= 2^[(k-1)/2] = 2^[k/2 + 1/2 - 1] >= 2^(ceil(k/2) - 1)
    // To calculate ceil(k/2), do k/2 but add 1 to k if positive.
    let k0: i32 = (k > 0) as i32;
    let mut upper: FixedPt = fixedpt_exp2(((k + k0) / 2) as i32);
    let mut lower = upper / 2;

    while upper != lower + 1 {
        x = (upper + lower) / 2;
        fx = fixedpt_mult(x, x) - u;

        if fx == 0 {
            break;
        } else if fx > 0 {
            upper = x;
        } else {
            lower = x;
        }
    }

    return x;
}

pub fn fixedpt_pow(base: FixedPt, exp: i32) -> FixedPt {
    let mut basen = base;
    let mut expn = exp;
    if base == 0 {
        return 0;
    }

    if exp < 0 {
        basen = fixedpt_div(FIXED_PT_FACTOR, base);
        expn = -exp;
    }

    let mut result = FIXED_PT_FACTOR;
    let mut err = 0;

    while expn > 0 {
        result = result * basen + (err * basen) / FIXED_PT_FACTOR;
        err = result % FIXED_PT_FACTOR;
        result /= FIXED_PT_FACTOR;
        expn -= 1;
    }

    return result + fixedpt_round(err);
}
