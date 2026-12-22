//! Fixed-width ordering and membership, and single-pass evaluation of
//! immutable card predicates.

// A printed formula is a tree of refinements and sums. Traverse its
// actual operands from left to right, keeping just the outstanding
// operations. A literal (the usual case) needs no allocation.
enum Formula<T: 'static> {
    Literal,
    Unary(T),
    Sum(&'static [T]),
}
fn number<T: Copy + 'static, N: Copy + Default>(
    mut term: T,
    children: impl Fn(T) -> Formula<T>,
    literal: impl Fn(T) -> N,
    unary: impl Fn(T, N) -> N,
    add: impl Fn(N, N) -> N,
) -> N {
    enum Frame<T: 'static, N> {
        Unary(T),
        Sum(N, &'static [T]),
    }
    let mut pending = Vec::new();
    loop {
        let mut result = match children(term) {
            Formula::Literal => literal(term),
            Formula::Unary(child) => {
                pending.push(Frame::Unary(term));
                term = child;
                continue;
            }
            Formula::Sum([]) => N::default(),
            Formula::Sum([first, rest @ ..]) => {
                pending.push(Frame::Sum(N::default(), rest));
                term = *first;
                continue;
            }
        };
        loop {
            match pending.pop() {
                None => return result,
                Some(Frame::Unary(op)) => result = unary(op, result),
                Some(Frame::Sum(total, rest)) => {
                    result = add(total, result);
                    if let Some((next, tail)) = rest.split_first() {
                        pending.push(Frame::Sum(result, tail));
                        term = *next;
                        break;
                    }
                }
            }
        }
    }
}

pub(super) fn amount(value: super::AmountValue, read: impl Fn(super::AmountValue) -> u128) -> u128 {
    use super::{AmountValue::*, CapacityExt};
    number(
        value,
        |v| match v {
            Divided { value, .. } | Multiple { value, .. } => Formula::Unary(*value),
            Sum(terms) => Formula::Sum(terms),
            _ => Formula::Literal,
        },
        read,
        |op, n| match op {
            Divided { divisor, .. } => n / u128::from(divisor.get()),
            Multiple { factor, .. } => n
                .checked_mul(u128::from(factor))
                .capacity("effect amount representation exhausted"),
            _ => unreachable!(),
        },
        |a, b| a.checked_add(b).capacity("effect sum exhausted"),
    )
}

pub(super) fn stat(value: super::StatValue, read: impl Fn(super::StatValue) -> i128) -> i128 {
    use super::{CapacityExt, StatValue::*};
    number(
        value,
        |v| match v {
            Parity { value, .. } | Not(value) | AtLeast { value, .. } | GroupsOf { value, .. } => {
                Formula::Unary(*value)
            }
            Sum(terms) => Formula::Sum(terms),
            _ => Formula::Literal,
        },
        read,
        |op, n| match op {
            Parity { odd, .. } => i128::from((n % 2 != 0) == odd),
            Not(_) => i128::from(n == 0),
            AtLeast { minimum, .. } => i128::from(n >= i128::from(minimum)),
            GroupsOf { size, .. } => n.max(0) / i128::from(size.get()),
            _ => unreachable!(),
        },
        |a, b| a.checked_add(b).capacity("stat sum exhausted"),
    )
}

pub(super) enum Term<T: 'static> {
    Leaf,
    Refine(T),
    Any(&'static [T]),
    All(&'static [T]),
}

/// Evaluate an authored expression on one object. Frames contain only the
/// remaining clauses of that expression. Every clause is read at most once,
/// preserving short-circuit order and checking a base before its refinement.
pub(super) fn evaluate<T: Copy + 'static>(
    mut term: T,
    children: impl Fn(T) -> Term<T>,
    test: impl Fn(T) -> bool,
) -> bool {
    let mut pending = Vec::new();
    loop {
        let mut value = match children(term) {
            Term::Leaf => test(term),
            Term::Refine(base) => {
                pending.push(Term::Refine(term));
                term = base;
                continue;
            }
            Term::Any(terms) => {
                pending.push(Term::Any(terms));
                false
            }
            Term::All(terms) => {
                pending.push(Term::All(terms));
                true
            }
        };
        loop {
            match pending.pop() {
                None => return value,
                Some(Term::Refine(next)) if value => value = test(next),
                Some(Term::Any([first, rest @ ..])) if !value => {
                    pending.push(Term::Any(rest));
                    term = *first;
                    break;
                }
                Some(Term::All([first, rest @ ..])) if value => {
                    pending.push(Term::All(rest));
                    term = *first;
                    break;
                }
                _ => (),
            }
        }
    }
}

// Stable ordering for rules IDs. Each pass uses a constant number of buckets.
pub(super) fn order<T>(values: &mut Vec<T>, key: impl Fn(&T) -> u128) {
    if values.is_sorted_by_key(&key) {
        return;
    }
    let anchor = key(&values[0]);
    let mut differs = values.iter().fold(0, |mask, v| mask | (key(v) ^ anchor));
    let mut bins: [Vec<T>; 16] = Default::default();
    let mut shift = 0;
    while differs != 0 {
        if differs & 15 != 0 {
            for v in values.drain(..) {
                bins[((key(&v) >> shift) & 15) as usize].push(v);
            }
            for bin in &mut bins {
                values.append(bin);
            }
        }
        shift += 4;
        differs >>= 4;
    }
}

/// A price may depend on an exact amount or on the interval between
/// two discontinuities. Bound the *number of world-wide probes*, not
/// the amount, and never merge across an omitted boundary. Keep both ends
/// of exceptionally fragmented domains. A normal numeric range occupies
/// one band regardless of the magnitude of its upper bound.
pub(super) fn price_bands<I>(values: I) -> impl Iterator<Item = I::Item>
where
    I: ExactSizeIterator,
{
    const EDGE: usize = 32;
    let skip = values.len().saturating_sub(EDGE * 2);
    values
        .enumerate()
        .filter_map(move |(i, value)| (i < EDGE || i >= EDGE + skip).then_some(value))
}

pub(super) fn identity(r: Option<super::ObjectRef>) -> u128 {
    r.map_or(0, |r| {
        1 + ((u128::from(r.card) << 64) | u128::from(r.generation))
    })
}

/// Numeric membership without comparison trees or hash-collision chains.
/// Each path in this compressed binary trie tests strictly descending bits.
/// At most 128 probes and two new nodes per distinct key.
#[derive(Default)]
pub(super) struct IdSet {
    nodes: Vec<Node>,
}
#[derive(Clone, Copy)]
enum Node {
    Leaf(u128),
    Branch { bit: u32, children: [usize; 2] },
}

impl IdSet {
    pub(super) fn objects(objects: &[super::ObjectRef]) -> Self {
        let mut ids = Self::default();
        for &r in objects {
            ids.insert(identity(Some(r)));
        }
        ids
    }
    pub(super) fn len(&self) -> usize {
        self.nodes.len().div_ceil(2)
    }
    fn leaf(&self, key: u128) -> u128 {
        let mut i = 0;
        loop {
            match self.nodes[i] {
                Node::Leaf(value) => return value,
                Node::Branch { bit, children } => i = children[((key >> bit) & 1) as usize],
            }
        }
    }
    pub(super) fn contains(&self, key: impl Into<u128>) -> bool {
        let key = key.into();
        !self.nodes.is_empty() && self.leaf(key) == key
    }
    pub(super) fn insert(&mut self, key: impl Into<u128>) -> bool {
        let key = key.into();
        if self.nodes.is_empty() {
            self.nodes.push(Node::Leaf(key));
            return true;
        }
        let diff = self.leaf(key) ^ key;
        if diff == 0 {
            return false;
        }
        let split = 127 - diff.leading_zeros();
        let mut i = 0;
        while let Node::Branch { bit, children } = self.nodes[i]
            && bit > split
        {
            i = children[((key >> bit) & 1) as usize];
        }
        let old = self.nodes.len();
        self.nodes.push(self.nodes[i]);
        self.nodes.push(Node::Leaf(key));
        let side = ((key >> split) & 1) as usize;
        self.nodes[i] = Node::Branch {
            bit: split,
            children: [old + 1 - side, old + side],
        };
        true
    }
}

pub(super) fn target(value: super::Target) -> u128 {
    use super::Target;
    match value {
        Target::Player(p) => p.index() as u128,
        Target::Card(id) => (1 << 64) | u128::from(id),
        Target::Spell(id) => (2 << 64) | u128::from(id),
        Target::Stack(serial) => (3 << 64) | u128::from(serial),
    }
}
pub(super) fn bound(value: &super::BoundTarget) -> u128 {
    (u128::from(value.group) << 66) | target(value.target)
}
