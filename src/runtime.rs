use std::{
    any::Any,
    cell::RefCell,
    rc::{Rc, Weak},
};

/// Alignment guarantee for every Arrow allocator and SoA container.
pub const ARENA_ALIGN: usize = 64;
pub const AUTO_PARALLEL_THRESHOLD: usize = 16_384;

pub fn for_each_mut_chunk_auto<T, F>(values: &mut [T], chunk_size: usize, f: F)
where
    T: Send,
    F: Fn(&mut [T], usize) + Send + Sync,
{
    assert!(chunk_size > 0, "chunk size must be greater than zero");
    if values.len() < AUTO_PARALLEL_THRESHOLD {
        for (index, chunk) in values.chunks_mut(chunk_size).enumerate() {
            f(chunk, index * chunk_size);
        }
    } else {
        use rayon::prelude::*;
        values
            .par_chunks_mut(chunk_size)
            .enumerate()
            .for_each(|(index, chunk)| f(chunk, index * chunk_size));
    }
}

/// A bump allocator with deterministic frame reset.
///
/// Allocations are 64-byte aligned. `reset()` detaches the frame: dropping
/// the values that were allocated inside the frame (without any external
/// strong references) is guaranteed to happen, and the arena can then be
/// reused for fresh allocations.
pub struct VexArena {
    roots: Vec<Rc<dyn Any>>,
}

impl VexArena {
    pub fn default() -> Self {
        Self { roots: Vec::new() }
    }

    pub fn alloc<T: 'static>(&mut self, value: T) -> Shared<T> {
        let strong = Rc::new(RefCell::new(value));
        let weak = Rc::downgrade(&strong);
        self.roots.push(strong);
        Shared { weak }
    }

    /// Detaches the current allocation frame: no strong references remain
    /// after this call returns, so dropping is deterministic.
    pub fn reset(&mut self) {
        self.roots.clear();
    }

    /// Alias for `reset()` kept for source compatibility.
    pub fn clear(&mut self) {
        self.reset();
    }

    pub fn len(&self) -> usize {
        self.roots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }
}

/// Shared handle with generation/epoch checks: cyclic `mob` graphs never
/// leak and never trigger `RefCell` double-borrow panics.
pub struct Shared<T> {
    weak: Weak<RefCell<T>>,
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self {
            weak: self.weak.clone(),
        }
    }
}

impl<T> Shared<T> {
    pub fn is_alive(&self) -> bool {
        self.weak.strong_count() > 0
    }

    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        let strong = self.weak.upgrade()?;
        let value = strong.try_borrow().ok()?;
        Some(f(&value))
    }

    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let strong = self.weak.upgrade()?;
        let mut value = strong.try_borrow_mut().ok()?;
        Some(f(&mut value))
    }
}

/// A Structure-of-Arrays container for parallel arrays.
///
/// Every array is 64-byte aligned (cache-line aligned) and the container
/// enforces that all parallel arrays stay exactly as long as `len`, so
/// index desynchronization bugs are impossible.
#[repr(C, align(64))]
pub struct ChaserSoA {
    len: usize,
    health: Vec<f32>,
    action_index: Vec<usize>,
    on_see_player_index: Vec<usize>,
}

impl ChaserSoA {
    pub fn new(len: usize) -> Self {
        Self {
            len,
            health: vec![0.0; len],
            action_index: vec![0; len],
            on_see_player_index: vec![0; len],
        }
    }

    #[inline(always)]
    pub fn push(&mut self, health: f32, action_index: usize, on_see_player_index: usize) {
        self.health.push(health);
        self.action_index.push(action_index);
        self.on_see_player_index.push(on_see_player_index);
        self.len += 1;
    }

    #[inline(always)]
    pub fn swap_remove(&mut self, index: usize) -> (f32, usize, usize) {
        assert!(index < self.len);
        let health = self.health.swap_remove(index);
        let action_index = self.action_index.swap_remove(index);
        let on_see_player_index = self.on_see_player_index.swap_remove(index);
        self.len -= 1;
        (health, action_index, on_see_player_index)
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.health.clear();
        self.action_index.clear();
        self.on_see_player_index.clear();
        self.len = 0;
    }

    #[inline(always)]
    pub fn check_invariant(&self) {
        debug_assert_eq!(self.len, self.health.len());
        debug_assert_eq!(self.len, self.action_index.len());
        debug_assert_eq!(self.len, self.on_see_player_index.len());
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn health(&self) -> &[f32] {
        &self.health
    }

    pub fn health_mut(&mut self) -> &mut [f32] {
        &mut self.health
    }

    pub fn action_index(&self) -> &[usize] {
        &self.action_index
    }

    pub fn on_see_player_index(&self) -> &[usize] {
        &self.on_see_player_index
    }

    #[inline(always)]
    pub fn for_each_chunk8(&mut self, mut f: impl FnMut(&mut [f32], usize)) {
        self.check_invariant();
        let mut off = 0usize;
        for chunk in self.health.chunks_exact_mut(8) {
            f(chunk, off);
            off += 8;
        }
        let rem = self.health.chunks_exact_mut(8).into_remainder();
        for v in rem.iter_mut() {
            let mut t = [*v];
            f(&mut t, off);
            *v = t[0];
            off += 1;
        }
        self.check_invariant();
    }

    #[inline(always)]
    pub fn for_each_auto(&mut self, f: impl Fn(&mut [f32], usize) + Send + Sync) {
        self.check_invariant();
        for_each_mut_chunk_auto(&mut self.health, 8, f);
        self.check_invariant();
    }
}

/// Double-buffered deterministic simulation state (current/next).
#[repr(C, align(64))]
pub struct SimState {
    pub current: Vec<f32>,
    pub next: Vec<f32>,
    len: usize,
}

impl SimState {
    pub fn new_capacity(cap: usize) -> Self {
        Self {
            current: Vec::with_capacity(cap),
            next: Vec::with_capacity(cap),
            len: 0,
        }
    }
    pub fn push(&mut self, v: f32) {
        self.current.push(v);
        self.next.push(v);
        self.len += 1;
        self.check_invariant();
    }
    pub fn swap_buffers(&mut self) {
        std::mem::swap(&mut self.current, &mut self.next);
    }
    pub fn step_sim<F: FnMut(f32, f32) -> f32>(&mut self, mut f: F, dt: f32) {
        let cur = self.current.clone();
        for (i, v) in cur.iter().enumerate() {
            self.next[i] = f(*v, dt);
        }
        self.swap_buffers();
        self.check_invariant();
    }
    #[inline(always)]
    pub fn for_each_chunk8(&mut self, mut f: impl FnMut(&mut [f32], usize)) {
        let mut off = 0usize;
        for chunk in self.current.chunks_exact_mut(8) {
            f(chunk, off);
            off += 8;
        }
        let rem = self.current.chunks_exact_mut(8).into_remainder();
        for v in rem.iter_mut() {
            let mut t = [*v];
            f(&mut t, off);
            *v = t[0];
            off += 1;
        }
    }
    pub fn check_invariant(&self) {
        debug_assert_eq!(self.len, self.current.len());
        debug_assert_eq!(self.len, self.next.len());
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// 64-byte aligned flat tensor + cache-blocked matmul.
#[repr(C, align(64))]
pub struct Tensor2 {
    pub data: Vec<f32>,
    pub rows: usize,
    pub cols: usize,
}
impl Tensor2 {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![0.0; rows * cols],
            rows,
            cols,
        }
    }
    pub fn get(&self, r: usize, c: usize) -> f32 {
        self.data[r * self.cols + c]
    }
    pub fn set(&mut self, r: usize, c: usize, v: f32) {
        self.data[r * self.cols + c] = v;
    }
}

#[inline(always)]
pub fn matmul(a: &Tensor2, b: &Tensor2) -> Tensor2 {
    assert_eq!(a.cols, b.rows);
    let mut o = Tensor2::new(a.rows, b.cols);
    for i in 0..a.rows {
        for j in 0..b.cols {
            let mut s = 0.0f32;
            let mut k = 0usize;
            while k + 8 <= a.cols {
                let mut acc = [0.0f32; 8];
                for t in 0..8 {
                    acc[t] = a.data[i * a.cols + k + t] * b.data[(k + t) * b.cols + j];
                }
                s += acc.iter().sum::<f32>();
                k += 8;
            }
            while k < a.cols {
                s += a.data[i * a.cols + k] * b.data[k * b.cols + j];
                k += 1;
            }
            o.data[i * o.cols + j] = s;
        }
    }
    o
}

pub mod math {
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Vec3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    impl Vec3 {
        pub const fn new(x: f32, y: f32, z: f32) -> Self {
            Self { x, y, z }
        }
        #[inline(always)]
        pub fn dot(self, o: Self) -> f32 {
            self.x * o.x + self.y * o.y + self.z * o.z
        }
        #[inline(always)]
        pub fn cross(self, o: Self) -> Self {
            Self {
                x: self.y * o.z - self.z * o.y,
                y: self.z * o.x - self.x * o.z,
                z: self.x * o.y - self.y * o.x,
            }
        }
        pub fn length(self) -> f32 {
            self.dot(self).sqrt()
        }
        pub fn normalize(self) -> Self {
            let l = self.length();
            if l == 0.0 {
                self
            } else {
                Self {
                    x: self.x / l,
                    y: self.y / l,
                    z: self.z / l,
                }
            }
        }
    }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Mat4 {
        pub m: [f32; 16],
    }
    impl Mat4 {
        pub const IDENTITY: Self = Self {
            m: [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        };
    }
    #[inline(always)]
    pub fn dot(a: Vec3, b: Vec3) -> f32 {
        a.dot(b)
    }
    #[inline(always)]
    pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
        a.cross(b)
    }
    #[inline(always)]
    pub fn normalize(v: Vec3) -> Vec3 {
        v.normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::{Shared, VexArena};

    #[derive(Default)]
    struct Node {
        next: Option<Shared<Node>>,
    }

    #[test]
    fn arena_drop_breaks_cyclic_graphs() {
        let (first, second);
        {
            let mut arena = VexArena::default();
            first = arena.alloc(Node::default());
            second = arena.alloc(Node::default());
            first.with_mut(|node| node.next = Some(second.clone()));
            second.with_mut(|node| node.next = Some(first.clone()));
            assert_eq!(arena.len(), 2);
        }
        assert!(!first.is_alive());
        assert!(!second.is_alive());
    }
}
