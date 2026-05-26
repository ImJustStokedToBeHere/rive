use std::fmt::Display;

use index_vec::define_index_type;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub enum ItemCategory {
    #[default]
    None
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub enum ItemKind {
    #[default]
    None
}

define_index_type! {
    // #[orderable]
    #[derive(Default)]
    pub struct ItemIndex = u32;
    MAX_INDEX = u32::MAX as usize;
}

impl Display for ItemIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self._raw)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemId {
    idx: ItemIndex
}

impl Display for ItemId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.idx)
    }
}

impl ItemId {
    pub const EMPTY_INDEX: ItemIndex = ItemIndex { _raw: u32::MAX };
    pub const EMPTY: ItemId = ItemId { idx: Self::EMPTY_INDEX };

    pub fn new_local(index: u32) -> Self {
        // Self { idx: Cell::new(NodeIndex::from_raw(index)) }
        Self { idx: ItemIndex::from_raw(index) }
    }

    pub fn index(&self) -> usize {
        self.idx.index()
    }
}

impl Default for ItemId {
    fn default() -> Self {
        Self { idx: Default::default() }
    }
}
