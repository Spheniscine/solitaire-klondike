use std::ops::Range;

use serde::{Deserialize, Serialize};
use serde_tuple::{Deserialize_tuple, Serialize_tuple};
use strum::{IntoEnumIterator, VariantArray};
use strum_macros::{EnumIter, VariantArray};

use crate::game::{Card, DECK_SIZE, NUM_SUITS};

#[derive(Copy, Clone, Serialize, Deserialize, Debug, PartialEq, Eq, EnumIter, VariantArray)]
#[repr(u8)]
pub enum DepotRole {
    Foundation,
    Stock,
    Waste,
    Tableau,
}

pub const NUM_DEPOTS: usize = {
    let mut sum = 0;
    let mut index = 0;
    while index < DepotRole::VARIANTS.len() {
        sum += DepotRole::VARIANTS[index].number_of();
        index += 1;
    }
    sum
};

impl DepotRole {
    pub const fn number_of(&self) -> usize {
        match self {
            DepotRole::Foundation => NUM_SUITS,
            DepotRole::Stock => 1,
            DepotRole::Waste => 1,
            DepotRole::Tableau => 7,
        }
    }

    pub const fn offset(self) -> usize {
        let mut sum = 0;
        let mut index = 0;
        loop {
            if index == self as usize { return sum; }
            sum += DepotRole::VARIANTS[index].number_of();
            index += 1;
        }
    }

    pub const fn range(self) -> Range<usize> {
        self.offset() .. self.offset() + self.number_of()
    }

    pub fn role_and_subindex(i: usize) -> Option<(DepotRole, usize)> {
        for role in Self::iter() {
            if role.range().contains(&i) {
                return Some((role, i - role.offset()))
            }
        }
        None
    }

    pub fn role(i: usize) -> Option<DepotRole> {
        Self::role_and_subindex(i).map(|x| x.0)
    }

    pub fn id(self, i: usize) -> usize {
        self.offset() + i
    }

    pub fn is_face_up(self) -> bool {
        self != DepotRole::Stock
    }
}

#[derive(Copy, Clone, Serialize_tuple, Deserialize_tuple, Debug, PartialEq, Eq)]
pub struct BoardPos {
    pub depot_index: usize,
    pub card_index: usize,
}

impl BoardPos {
    pub fn new(depot_index: usize, card_index: usize) -> Self {
        Self { depot_index, card_index }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum AnimationAct {
    Move { cards: Vec<Card>, pos1: BoardPos, pos2: BoardPos, rev: bool },
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Board {
    pub depots: Vec<Vec<Card>>,
    pub selected: Option<BoardPos>,
    pub animation_acts: Vec<AnimationAct>,
    pub num_passes: u32,
}

impl Board {
    pub fn empty() -> Self {
        Self {
            depots: vec![vec![]; NUM_DEPOTS],
            selected: None,
            animation_acts: vec![],
            num_passes: 0,
        }
    }

    pub fn from_deal(mut deal: &[Card]) -> Self {
        use DepotRole::*;
        assert_eq!(deal.len(), DECK_SIZE);

        let mut res = Self::empty();
        for i in 0..Tableau.number_of() {
            for j in i..Tableau.number_of() {
                let mut card = *deal.split_off_first().unwrap();
                card.tapped = i != j;
                res.depots[Tableau.id(j)].push(card);
            }
        }
        res.depots[Stock.id(0)].extend_from_slice(deal);
        res.num_passes = 1;

        res
    }

    pub fn do_move(&mut self, pos1: BoardPos, pos2: BoardPos, rev: bool) {
        self.selected = None;
        let mut cards = self.depots[pos1.depot_index].drain(pos1.card_index ..).collect::<Vec<_>>();
        if rev { cards.reverse(); }
        self.animation_acts.push(
            AnimationAct::Move { 
                cards, pos1, pos2, rev 
            }
        );
    }

    pub fn do_flip(&mut self, pos: BoardPos) {
        self.selected = None;
        let entry = &mut self.depots[pos.depot_index][pos.card_index];
        entry.tapped = !entry.tapped;
    }

    pub fn advance_actions(&mut self) {
        for act in self.animation_acts.drain(..) {
            match act {
                AnimationAct::Move { cards, pos2, .. } => {
                    self.depots[pos2.depot_index].extend(cards);
                },
            }
        }
    }

    pub fn top_pos(&self, depot: usize) -> BoardPos {
        BoardPos::new(depot, self.depots[depot].len())
    }

    pub fn last_pos(&self, depot: usize) -> BoardPos {
        BoardPos::new(depot, self.depots[depot].len().wrapping_sub(1))
    }
}