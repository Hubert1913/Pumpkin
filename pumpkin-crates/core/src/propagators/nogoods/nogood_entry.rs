#[derive(Clone, Debug, Default)]
pub(crate) struct NogoodEntry {
    /// Index of the first [`PredicateId`] of the nogood in [`ArenaAllocator::nogoods`]
    pub(crate) offset: usize,
    /// Whether the nogood has been marked as deleted (removed from [`NogoodPropagator::learned_nogood_ids`]);
    /// this means that it can be replaced by another nogood in the future.
    pub(crate) is_deleted: bool,
    /// Number of predicates in the nogood
    pub(crate) length: u32,
}

impl NogoodEntry {
    pub(crate) fn new_nogood_entry(offset: usize, length: u32) -> Self {
        NogoodEntry {
            offset,
            is_deleted: false,
            length,
        }
    }
}
