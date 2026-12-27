use std::time::Duration;

use enum_map::EnumMap;
use rand::{Rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use strum::{EnumCount, IntoEnumIterator};

use crate::{components::LocalStorage, game::{Board, BoardPos, Card, DECK_SIZE, DepotRole, NUM_RANKS, RANK_MAX, RANKS, SettingsState, Skin, Suit}};

pub const ANIMATION_DURATION: Duration = Duration::from_millis(200);
pub type AnimationKey = u16;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum ActionRecord {
    Move {
        pos1: BoardPos,
        pos2: BoardPos,
        rev: bool,
    },
    Flip {
        pos: BoardPos,
    },
    NewPass,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ScreenState {
    #[default] Game, 
    Settings, NewGame, Help,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, strum_macros::Display, PartialOrd, Ord)]
#[strum(serialize_all = "title_case")]
pub enum GameVariant {
    Easy, Medium, Hard, GoldRush,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct GameState {
    pub board: Board,
    pub deal: Vec<Card>,
    #[serde(skip)]
    pub animation_key: AnimationKey, // used for syncing and to provide animator components with cycling keys
    pub history: Vec<ActionRecord>,
    pub undo_stack: Vec<usize>,
    pub already_won: bool,
    pub num_wins: i32,

    pub variant: GameVariant,
    #[serde(default)]
    pub screen_state: ScreenState,
    #[serde(skip)]
    pub new_player: bool,

    pub allow_undo: bool,
    pub auto_play: bool,
    pub skin: Skin,
}

impl GameState {
    pub fn new_deal(rng: &mut impl Rng) -> Vec<Card> {
        let mut deck = Vec::with_capacity(DECK_SIZE);
        for rank in RANKS {
            for suit in Suit::iter() {
                deck.push(Card { rank, suit, tapped: false });
            }
        }

        deck.shuffle(rng);
        deck
    }

    pub fn init() -> Self {
        let variant = GameVariant::Easy;

        let res = Self {
            board: Board::empty(),
            deal: vec![],
            animation_key: 0,
            history: vec![],
            undo_stack: vec![],
            already_won: false,
            num_wins: 0,

            variant,
            screen_state: ScreenState::NewGame,
            new_player: true,

            allow_undo: true,
            auto_play: true,
            skin: Skin::default(),
        };

        res
    }

    pub fn can_stack(&self, back: Card, front: Card) -> bool {
        back.suit.color() != front.suit.color() && front.rank + 1 == back.rank
    }

    pub fn can_sort(&self, back: Card, front: Card) -> bool {
        back.suit == front.suit && back.rank + 1 == front.rank
    }

    pub fn can_select(&self, pos: BoardPos) -> bool {
        let depot = pos.depot_index;
        let ord = pos.card_index;

        if ord >= self.board.depots[depot].len() {
            return false;
        }
        let slice = &self.board.depots[depot][ord..];
        if slice[0].tapped { return false; }

        let Some(role) = DepotRole::role(depot) else { return false };
        match role {
            DepotRole::Foundation => false,
            DepotRole::Stock => false,
            DepotRole::Waste => { slice.len() <= 1 },
            DepotRole::Tableau => {
                slice.windows(2).all(|w| self.can_stack(w[0], w[1]))
            },
        }
    }

    pub fn can_move(&self, pos1: BoardPos, pos2: BoardPos) -> bool {
        if pos1.depot_index == pos2.depot_index { return false; }
        let depot1 = &self.board.depots[pos1.depot_index];
        let depot2 = &self.board.depots[pos2.depot_index];
        let num_moved = depot1.len() - pos1.card_index;
        if pos2.card_index != depot2.len() { return false; }

        let card = depot1[pos1.card_index];
        let Some(role) = DepotRole::role(pos2.depot_index) else { return false };
        match role {
            DepotRole::Foundation => {
                num_moved == 1 && if let Some(&c) = depot2.last() {
                    self.can_sort(c, card)
                } else {
                    1 == card.rank
                }
            },
            DepotRole::Stock => false,
            DepotRole::Waste => false,
            DepotRole::Tableau => {
                if let Some(&c) = depot2.last() {
                    self.can_stack(c, card)
                } else {
                    card.rank == RANK_MAX
                }
            },
        }
    }

    fn do_move_raw(&mut self, pos1: BoardPos, pos2: BoardPos, rev: bool) {
        self.board.do_move(pos1, pos2, rev);
        self.history.push(ActionRecord::Move { pos1, pos2, rev });
    }

    fn do_flip_raw(&mut self, pos: BoardPos) {
        self.board.do_flip(pos);
        self.history.push(ActionRecord::Flip { pos });
    }

    fn do_new_pass_raw(&mut self) {
        self.board.num_passes += 1;
        self.history.push(ActionRecord::NewPass);
    }

    pub fn is_busy(&self) -> bool {
        self.is_acting()
    }

    pub fn is_acting(&self) -> bool {
        !self.board.animation_acts.is_empty()
    }

    pub fn is_won(&self) -> bool {
        DepotRole::Foundation.range().all(|i| {
            self.board.depots[i].len() == NUM_RANKS
        })
    }

    pub fn undo_possible(&self) -> bool {
        self.allow_undo && !self.history.is_empty()
    }

    pub fn undo(&mut self) {
        if self.is_busy() || !self.undo_possible() { return; }
        let Some(target_len) = self.undo_stack.pop() else {return};
        while self.history.len() > target_len {
            let rec = self.history.pop().unwrap();
            match rec {
                ActionRecord::Move { pos1, pos2, rev } => {
                    self.board.do_move(pos2, pos1, rev)
                },
                ActionRecord::Flip { pos } => {
                    self.board.do_flip(pos);
                },
                ActionRecord::NewPass => {
                    self.board.num_passes -= 1;
                },
            }
            self.board.advance_actions(); // no animation, as repeated card moves on same card causes problems
        }
        LocalStorage.save_game_state(&self);
    }

    pub fn restart(&mut self) {
        if self.history.is_empty() || !self.undo_possible() { return; }
        self.board = Board::from_deal(&self.deal);
        self.history.clear();
        LocalStorage.save_game_state(&self);
    }

    pub fn new_game(&mut self) {
        self.screen_state = ScreenState::NewGame;
    }

    pub fn new_game_with_variant(&mut self, variant: GameVariant) {
        self.variant = variant;
        let deal = Self::new_deal(&mut rand::rng());
        self.board = Board::from_deal(&deal);
        self.deal = deal;
        self.undo_stack.clear();
        self.history.clear();
        self.already_won = false;
        self.screen_state = ScreenState::Game;
        LocalStorage.save_game_state(&self);
    }

    fn num_cards_to_deal(&self) -> usize {
        match self.variant {
            GameVariant::Easy => 1,
            GameVariant::Medium => 2,
            GameVariant::Hard => 3,
            GameVariant::GoldRush => 4u32.saturating_sub(self.board.num_passes) as _,
        }
    }


    pub fn can_refresh_stock(&self) -> bool {
        self.variant != GameVariant::GoldRush || self.board.num_passes < 3
    }

    pub fn onclick(&mut self, pos: BoardPos) {
        if self.is_busy() { return; }

        if DepotRole::role(pos.depot_index) == Some(DepotRole::Stock) {
            if self.board.depots[pos.depot_index].is_empty() {
                if !self.can_refresh_stock() { return; }
                if self.board.depots[DepotRole::Waste.id(0)].is_empty() { return; }
                let src = BoardPos::new(DepotRole::Waste.id(0), 0);
                let dest = BoardPos::new(pos.depot_index, 0);
                self.undo_stack.push(self.history.len());
                self.do_move_raw(src, dest, true);
                self.do_new_pass_raw();
            } else {
                let mut src = self.board.top_pos(pos.depot_index);
                src.card_index = src.card_index.saturating_sub(self.num_cards_to_deal());
                let dest = self.board.top_pos(DepotRole::Waste.id(0));
                
                self.undo_stack.push(self.history.len());
                self.do_move_raw(src, dest, true);
            }
            return;
        }

        if let Some(src) = self.board.selected {
            if pos == src { 
                self.board.selected = None; 
                return;
            }
            if src.depot_index == pos.depot_index && self.can_select(pos) {
                self.board.selected = Some(pos);
                return;
            }

            let dest = BoardPos::new(pos.depot_index, pos.card_index.wrapping_add(1));
            if !self.can_move(src, dest) { return; }
            self.undo_stack.push(self.history.len());
            self.do_move_raw(src, dest, false);
        } else {
            if self.can_select(pos) {
                self.board.selected = Some(pos);
            }
        }
    }

    pub fn ondoubleclick(&mut self, pos: BoardPos) {
        if self.is_busy() { return; }
        if !self.can_select(pos) { return; } // needed, or illegal stacks can still be moved this way!
        for dest in DepotRole::Foundation.range() {
            let dest = BoardPos::new(dest, self.board.depots[dest].len());
            if self.can_move(pos, dest) {
                self.undo_stack.push(self.history.len());
                self.do_move_raw(pos, dest, false);
                return;
            }
        }
    }

    /// returns an EnumMap where each suit gives the rank that is safe to sort
    pub fn get_safe_sorts(&self) -> EnumMap<Suit, u8> {
        // first get the ranks of the cards that are already sorted
        let mut foundation_ranks = EnumMap::<Suit, u8>::default();
        for i in DepotRole::Foundation.range() {
            if let Some(card) = self.board.depots[i].last() {
                foundation_ranks[card.suit] = card.rank;
            }
        }

        // then going from the suit with the lowest ranks sorted to highest, check if the cards that may be placed on
        // the candidate are either already sorted, or would be safe to sort once uncovered
        let mut ite = Suit::iter();
        let mut order: [Suit; Suit::COUNT] = std::array::from_fn(|_| ite.next().unwrap());
        order.sort_by_key(|&s| foundation_ranks[s]);
        for s in order {
            let ans = foundation_ranks.iter().all(|(other, &rank)| {
                other.color() == s.color() || rank >= foundation_ranks[s]
            });
            if ans { foundation_ranks[s] += 1; }
        }
        foundation_ranks
    }

    fn safe_to_sort_from_waste(&self) -> bool {
        // do not autostack from waste for variants that deal more than one card, as it's not guaranteed safe
        // Gold Rush is safe after first pass, as the third and last pass is one-card deal, so cards can't be made inaccessible by sorting from the waste
        self.variant == GameVariant::Easy ||
        self.variant == GameVariant::GoldRush && self.board.num_passes > 1
    }

    pub fn check_auto_moves(&mut self) {
        if self.is_busy() { return; }

        // flip exposed facedown cards, happens regardless of autoplay setting
        for depot in DepotRole::Tableau.range() {
            if self.board.depots[depot].last().is_some_and(|card| card.tapped) {
                let pos = self.board.last_pos(depot);
                self.do_flip_raw(pos);
            }
        }

        if !self.auto_play { return; }

        let safe_sorts = self.get_safe_sorts();
        let it = [
            DepotRole::Waste,
            DepotRole::Tableau,
        ].iter().flat_map(|r| r.range());

        for depot in it {
            if DepotRole::role(depot) == Some(DepotRole::Waste) && !self.safe_to_sort_from_waste() { continue; }

            if let Some(card) = self.board.depots[depot].last() {
                if safe_sorts[card.suit] != card.rank { continue; }
                let src = BoardPos::new(depot, self.board.depots[depot].len() - 1);
                for dest in DepotRole::Foundation.range() {
                    let dest = BoardPos::new(dest, self.board.depots[dest].len());
                    if !self.can_move(src, dest) { continue; }
                    self.do_move_raw(src, dest, false);
                    return;
                }
            }
        }
    }

    pub fn advance_animations(&mut self, key: AnimationKey) {
        if key != self.animation_key { return; }
        self.animation_key = self.animation_key.wrapping_add(1);
        
        self.board.advance_actions();

        if self.is_won() {
            if !self.already_won {
                self.num_wins += 1;
                self.already_won = true;
            }
        } else {
            self.check_auto_moves();
        }

        if !self.is_busy() { LocalStorage.save_game_state(&self); }
    }

    pub fn new_settings_state(&self) -> SettingsState {
        SettingsState {
            allow_undo: self.allow_undo,
            auto_play: self.auto_play,
            skin: self.skin,
        }
    }

    pub fn apply_settings(&mut self, settings: &SettingsState){
        self.allow_undo = settings.allow_undo;
        self.auto_play = settings.auto_play;
        self.skin = settings.skin;
        LocalStorage.save_game_state(&self);
    }
}