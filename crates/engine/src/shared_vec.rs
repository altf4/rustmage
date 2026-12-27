//! Snapshot-owned buffers share storage until an independent branch mutates it.
use crate::engine::legality_work::{IndexWork, charge};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Eq)]
pub(crate) struct SharedVec<T>(Arc<Vec<T>>);
impl<T: PartialEq> PartialEq for SharedVec<T> {
    fn eq(&self, other: &Self) -> bool {
        charge(self.0.len());
        self.0 == other.0
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T> SharedVec<T> {
    // Keep point reads cheap when callers can also borrow the
    // backing vector through a coercion or a range.
    pub(crate) fn len(&self) -> usize {
        charge(1);
        Vec::len(&self.0)
    }
    pub(crate) fn is_empty(&self) -> bool {
        charge(1);
        Vec::is_empty(&self.0)
    }
    pub(crate) fn get(&self, index: usize) -> Option<&T> {
        charge(1);
        <[T]>::get(&self.0, index)
    }
    pub(crate) fn first(&self) -> Option<&T> {
        charge(1);
        <[T]>::first(&self.0)
    }
    pub(crate) fn last(&self) -> Option<&T> {
        charge(1);
        <[T]>::last(&self.0)
    }
    /// Reserve one complete pass before lending the iterator to a query.
    #[inline]
    pub(crate) fn iter(&self) -> std::slice::Iter<'_, T> {
        charge(self.0.len());
        self.0.iter()
    }
    pub(crate) fn as_slice(&self) -> &[T] {
        charge(self.0.len());
        self.0.as_slice()
    }
    pub(crate) fn contains(&self, item: &T) -> bool
    where
        T: PartialEq,
    {
        self.as_slice().contains(item)
    }
    /// Probe an ordered table without borrowing and charging every row.
    pub(crate) fn search_ordered_key<K: Ord>(
        &self,
        key: &K,
        mut key_for: impl FnMut(&T) -> K,
    ) -> Result<usize, usize> {
        self.0.binary_search_by_key(key, |row| {
            charge(1);
            key_for(row)
        })
    }
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T> Default for SharedVec<T> {
    fn default() -> Self {
        Self(Arc::new(Vec::new()))
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T> From<Vec<T>> for SharedVec<T> {
    fn from(values: Vec<T>) -> Self {
        Self(Arc::new(values))
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T> FromIterator<T> for SharedVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Vec::from_iter(iter).into()
    }
}
impl<T, I: std::slice::SliceIndex<[T]>> std::ops::Index<I> for SharedVec<T>
where
    I::Output: IndexWork,
{
    type Output = I::Output;
    fn index(&self, i: I) -> &Self::Output {
        let rows = &self.0[i];
        charge(IndexWork::rows_read(rows));
        rows
    }
}
impl<T: Clone, I: std::slice::SliceIndex<[T]>> std::ops::IndexMut<I> for SharedVec<T>
where
    I::Output: IndexWork,
{
    fn index_mut(&mut self, i: I) -> &mut Self::Output {
        &mut self.deref_mut()[i]
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T> Deref for SharedVec<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Self::Target {
        charge(self.0.len());
        &self.0
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T: Clone> DerefMut for SharedVec<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // Reserve the copy even on a unique branch, so a sibling
        // snapshot never changes what fits in a legal query.
        charge(self.0.len());
        Arc::make_mut(&mut self.0)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'a, T> IntoIterator for &'a SharedVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<'a, T: Clone> IntoIterator for &'a mut SharedVec<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T: Clone> IntoIterator for SharedVec<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        charge(self.0.len());
        Arc::unwrap_or_clone(self.0).into_iter()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<T: std::hash::Hash> std::hash::Hash for SharedVec<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        charge(self.0.len());
        self.0.hash(state);
    }
}
