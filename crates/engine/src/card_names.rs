//! Name-only Oracle metadata, independent of playable card implementation coverage.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn packed_lands() -> &'static str {
    crate::cards::generated::catalogue().land_names
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
static LANDS: OnceLock<Box<[CardName]>> = OnceLock::new();
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn land_names() -> &'static [CardName] {
    LANDS.get_or_init(|| {
        packed_lands()
            .lines()
            .filter_map(CardName::from_name)
            .collect()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn artifact_names() -> &'static [CardName] {
    static ARTIFACTS: OnceLock<Box<[CardName]>> = OnceLock::new();
    ARTIFACTS.get_or_init(|| {
        crate::cards::generated::catalogue()
            .artifact_names
            .lines()
            .filter_map(CardName::from_name)
            .collect()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn creature_names() -> &'static [CardName] {
    static CREATURES: OnceLock<Box<[CardName]>> = OnceLock::new();
    CREATURES.get_or_init(|| {
        crate::cards::generated::catalogue()
            .creature_names
            .lines()
            .filter_map(CardName::from_name)
            .collect()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn packed_names() -> &'static str {
    crate::cards::generated::catalogue().card_names
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn packed_interchangeable() -> &'static str {
    crate::cards::generated::catalogue().interchangeable_names
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
type NamePair = (&'static str, &'static str);
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
static INTERCHANGEABLE: OnceLock<Box<[NamePair]>> = OnceLock::new();
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
static NAMES: OnceLock<Box<[&'static str]>> = OnceLock::new();
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn names() -> &'static [&'static str] {
    NAMES.get_or_init(|| packed_names().lines().collect())
}
/// A comparison key only: observations and selected names retain their spelling.
/// Each original name maps to its interchangeable Oracle name (CR201.3).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn comparison_key(name: &str) -> &str {
    let pairs = INTERCHANGEABLE.get_or_init(|| {
        packed_interchangeable()
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    });
    pairs
        .binary_search_by_key(&name, |(original, _)| *original)
        .map_or(name, |index| pairs[index].1)
}
/// Nameless objects never share a name, including with each other (CR201.2a).
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub fn same_name(left: &str, right: &str) -> bool {
    if left.is_empty() || right.is_empty() {
        return false;
    }
    if left == right {
        return true;
    }
    left.split(" // ").any(|left| {
        !left.is_empty()
            && right.split(" // ").any(|right| {
                !right.is_empty()
                    && (left == right || comparison_key(left) == comparison_key(right))
            })
    })
}
/// An interned rules name. Public JSON contains its ordinary string, never an ID.
/// Name choices include cards outside the currently implemented Standard pool.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CardName(u32);
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CardName {
    pub fn from_name(name: &str) -> Option<Self> {
        names().binary_search(&name).ok().map(|i| Self(i as u32))
    }
    pub fn as_str(self) -> &'static str {
        names()[self.0 as usize]
    }
    /// Rules equality, including interchangeable Oracle names (CR201.4g).
    pub fn matches(self, name: &str) -> bool {
        same_name(self.as_str(), name)
    }
    pub fn is_land(self) -> bool {
        land_names()
            .binary_search_by_key(&self.0, |name| name.0)
            .is_ok()
    }
    pub fn is_basic_land(self) -> bool {
        static BASIC_LANDS: OnceLock<Box<[CardName]>> = OnceLock::new();
        BASIC_LANDS
            .get_or_init(|| {
                crate::cards::generated::catalogue()
                    .basic_land_names
                    .lines()
                    .filter_map(CardName::from_name)
                    .collect()
            })
            .binary_search_by_key(&self.0, |name| name.0)
            .is_ok()
    }
    pub fn is_artifact(self) -> bool {
        artifact_names()
            .binary_search_by_key(&self.0, |name| name.0)
            .is_ok()
    }
    pub fn is_creature(self) -> bool {
        creature_names()
            .binary_search_by_key(&self.0, |name| name.0)
            .is_ok()
    }
    pub fn creatures() -> impl Iterator<Item = Self> {
        creature_names().iter().copied()
    }
    pub fn artifacts() -> impl Iterator<Item = Self> {
        artifact_names().iter().copied()
    }
    pub fn lands() -> impl Iterator<Item = Self> {
        land_names().iter().copied()
    }
    pub fn all() -> impl Iterator<Item = Self> {
        (0..names().len() as u32).map(Self)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Serialize for CardName {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'de> Deserialize<'de> for CardName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Self::from_name(&name)
            .ok_or_else(|| serde::de::Error::custom("not a selectable Oracle card name"))
    }
}
