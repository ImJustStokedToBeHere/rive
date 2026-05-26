use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::engine::Engine;
use crate::math::RandGen;
use crate::math::RngType;

pub const MAX_GENERATION_ITERATIONS: usize = 1000;

pub fn fill_sequential_list(list: &mut [i16], len: usize) {
    for i in 0..len {
        list[i] = i as i16;
    }
}

pub fn gen_rand_index(rng: &mut RandGen, upper_bound: usize) -> usize {
    rng.rand_range(0, upper_bound as u64) as usize
}

pub fn shuffle_list<T: Sized>(list: &mut [T], len: usize, rng: &mut RandGen) {
    for i in (1..list.len()).rev() {
        // invariant: elements with index > i have been locked in place.
        list.swap(i, gen_rand_index(rng, i + 1));
    }
}
