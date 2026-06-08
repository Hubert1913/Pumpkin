use std::ops::Index;
use std::ops::IndexMut;
use std::ops::Range;

use crate::basic_types::PredicateId;
use crate::containers::KeyedVec;
use crate::containers::StorageKey;
use crate::propagators::nogoods::NogoodEntry;
use crate::propagators::nogoods::NogoodId;

/// An arena allocator for storing nogoods.
///
/// The idea is to avoid double indirection by storing one large structure with [`PredicateId`]s.
///
/// Currently, deleting nogoods is not supported.
#[derive(Clone, Default, Debug)]
pub(crate) struct ArenaAllocator {
    /// A list of [`PredicateId`]s representing the nogoods.
    ///
    /// If there is a [`NogoodId`] with value `i`, then the [`NogoodEntry`] at position `i` in
    /// [`ArenaAllocator::nogood_entries`] will contain a struct that specifies offset `k` (the
    /// index of the first [`NogoodId`] of that nogood) and length `l` (how many next elements
    /// belong to that nogood).
    nogoods: Vec<PredicateId>,
    /// The current id for the next [`NogoodId`] when a new nogood gets inserted.
    next_id: u32,
    /// The number of elements (i.e., [`PredicateId`]s), that are created when the arena is
    /// initialised.
    ///
    /// Note that it is lazily initialised, so that this memory is only allocated the first time
    /// that a nogood is added to the arena.
    initial_capacity: usize,
    /// For each nogood, stores
    /// - the index of its first [`PredicateId`] from [`ArenaAllocator::nogoods`]
    /// - whether the nogood was deleted
    /// - the length of the nogood
    nogood_entries: KeyedVec<NogoodId, NogoodEntry>,
}

impl ArenaAllocator {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            nogoods: Vec::default(),
            next_id: 0,
            initial_capacity: capacity,
            nogood_entries: Default::default(),
        }
    }

    /// Inserts the nogood consisting of [`PredicateId`]s and returns its corresponding
    /// [`NogoodId`].
    pub(crate) fn insert(&mut self, nogood: Vec<PredicateId>) -> NogoodId {
        if self.nogoods.is_empty() {
            self.nogoods.reserve_exact(self.initial_capacity);
            // Reserve space for 10 times fewer nogoods than predicates
            self.nogood_entries
                .reserve_exact(self.initial_capacity / 10);
        }

        let nogood_id = NogoodId::create_from_index(self.next_id as usize);
        self.next_id += 1;

        // Store the corresponding NogoodEntry
        // The first predicate of the new nogood will be placed at the end of `self.nogoods`,
        // so its offset is equal to the current length
        let _ = self.nogood_entries.push(NogoodEntry::new_nogood_entry(
            self.nogoods.len(),
            nogood.len() as u32,
        ));

        self.nogoods.extend(nogood);

        nogood_id
    }

    /// Returns a list of all the present [`NogoodId`]s.
    pub(crate) fn nogoods_ids(&self) -> impl Iterator<Item = NogoodId> + '_ {
        (0..self.next_id).map(|index| NogoodId::create_from_index(index as usize))
    }

    /// Returns the length of the nogood corresponding to the provided [`NogoodId`].
    fn len_of_nogood(&self, nogood_id: NogoodId) -> usize {
        self.nogood_entries[nogood_id].length as usize
    }

    /// Calculates the range of the nogood spanned by the nogood with ID [`NogoodId`].
    fn calculate_range_of_nogood(&self, nogood_id: NogoodId) -> Range<usize> {
        let len = self.len_of_nogood(nogood_id);
        let start = self.nogood_entries[nogood_id].offset;
        start..start + len
    }

    /// Gets the [`NogoodEntry`] corresponding to the given [`NogoodId`]
    pub(crate) fn get_nogood_entry(&self, nogood_id: NogoodId) -> &NogoodEntry {
        &self.nogood_entries[nogood_id]
    }

    /// Gets the [`NogoodEntry`] corresponding to the given [`NogoodId`] as mutable
    pub(crate) fn get_mut_nogood_entry(&mut self, nogood_id: NogoodId) -> &mut NogoodEntry {
        &mut self.nogood_entries[nogood_id]
    }
}

impl Index<NogoodId> for ArenaAllocator {
    type Output = [PredicateId];

    fn index(&self, index: NogoodId) -> &Self::Output {
        let nogood_range = self.calculate_range_of_nogood(index);

        &self.nogoods[nogood_range]
    }
}

impl IndexMut<NogoodId> for ArenaAllocator {
    fn index_mut(&mut self, index: NogoodId) -> &mut Self::Output {
        let nogood_range = self.calculate_range_of_nogood(index);

        &mut self.nogoods[nogood_range]
    }
}
