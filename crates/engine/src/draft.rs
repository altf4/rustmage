//! Booster draft decisions happen before deck construction. The caller provides
//! shuffled packs in seating order, one row per round. A pack being passed is
//! distinct from one currently being inspected, including for private looks.
use crate::cards::{Card, DraftAbility, authored};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DraftAction {
    Open,
    Pick(usize),
    /// Use an existing face-up card and take another card from this pack.
    Additional {
        source: usize,
        pick: usize,
    },
    Pass,
    WatchPlayer {
        source: usize,
        player: usize,
    },
    Inspect {
        source: usize,
        pack: usize,
    },
    Look(bool),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DraftLook {
    PlayerPick { player: usize, card: Card },
    PackPick { pack: usize, card: Card },
    Pack { pack: usize, cards: Vec<Card> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DraftView {
    pub pool: Vec<Card>,
    /// Pool positions are stable. A returned pick leaves a gap in the public list.
    pub face_up: Vec<(usize, usize, Card)>,
    pub revealed: Vec<(usize, Card)>,
    pub looks: Vec<DraftLook>,
    pub opened: Option<(usize, Vec<Card>)>,
    pub skips: usize,
    pub actions: Vec<DraftAction>,
}

#[derive(Clone, Default)]
struct Seat {
    queue: VecDeque<usize>,
    opened: Option<usize>,
    /// Pool length when the ordinary pick was made. Newly acquired grants
    /// cannot be used retroactively for that same pick.
    before_pick: Option<usize>,
    pool: Vec<Option<(Card, bool)>>,
    returned: Vec<Card>,
    skip: usize,
    looks: Vec<DraftLook>,
    optional: VecDeque<DraftLook>,
    watch: Vec<usize>,
}

#[derive(Clone)]
struct Pack {
    cards: Vec<Card>,
    watch: Vec<usize>,
}

/// A branch is an owned snapshot. Only pass a player's own view to that player.
#[derive(Clone)]
pub struct Draft {
    packs: Vec<Pack>,
    seats: Vec<Seat>,
    round: usize,
    reveals: Vec<(usize, Card)>,
}

fn ability(card: Card) -> Option<DraftAbility> {
    authored::rules(card)?.extras.draft
}

impl Draft {
    /// Reject incomplete seating rows, empty packs, and single-seat pods.
    pub fn new(rounds: Vec<Vec<Vec<Card>>>) -> Option<Self> {
        let seats = rounds.first()?.len();
        if seats < 2
            || rounds
                .iter()
                .any(|row| row.len() != seats || row.iter().any(Vec::is_empty))
        {
            return None;
        }
        let mut draft = Self {
            packs: rounds
                .into_iter()
                .flatten()
                .map(|cards| Pack {
                    cards,
                    watch: Vec::new(),
                })
                .collect(),
            seats: crate::engine::legality_work::table(Seat::default(), seats),
            round: 0,
            reveals: Vec::new(),
        };
        draft.deal();
        Some(draft)
    }

    fn deal(&mut self) {
        let start = self.round * self.seats.len();
        for (i, seat) in self.seats.iter_mut().enumerate() {
            seat.queue.push_back(start + i);
        }
    }

    pub fn finished(&self) -> bool {
        self.round * self.seats.len() == self.packs.len()
            && self.seats.iter().all(|s| s.optional.is_empty())
    }

    /// No action discloses an unrevealed pick or a card in an unopened pack.
    pub fn view(&self, player: usize) -> Option<DraftView> {
        let seat = self.seats.get(player)?;
        let mut face_up = Vec::new();
        for (owner, row) in self.seats.iter().enumerate() {
            for (i, pick) in row.pool.iter().enumerate() {
                if let Some((card, true)) = *pick {
                    face_up.push((owner, i, card));
                }
            }
        }
        Some(DraftView {
            pool: seat.pool.iter().flatten().map(|&(card, _)| card).collect(),
            face_up,
            revealed: self.reveals.clone(),
            looks: seat.looks.clone(),
            opened: seat.opened.map(|i| (i, self.packs[i].cards.clone())),
            skips: seat.skip,
            actions: self.actions(player),
        })
    }

    pub fn actions(&self, player: usize) -> Vec<DraftAction> {
        use DraftAction::*;
        let Some(seat) = self.seats.get(player) else {
            return Vec::new();
        };
        if !seat.optional.is_empty() {
            return vec![Look(false), Look(true)];
        }
        if self.round * self.seats.len() == self.packs.len() {
            return Vec::new();
        }
        let mut actions = Vec::new();
        if let Some(i) = seat.opened {
            if seat.skip != 0 || seat.before_pick.is_some() {
                actions.push(Pass);
            } else {
                actions.extend((0..self.packs[i].cards.len()).map(Pick));
            }
        } else if !seat.queue.is_empty() {
            actions.push(Open);
        }
        for (source, pick) in seat.pool.iter().enumerate() {
            let Some((card, true)) = *pick else { continue };
            match ability(card) {
                Some(DraftAbility::WatchNextPlayerPick) => {
                    actions
                        .extend((0..self.seats.len()).map(|player| WatchPlayer { source, player }));
                }
                Some(DraftAbility::InspectPack) => {
                    for (pack, p) in self.packs.iter().enumerate() {
                        if !p.cards.is_empty()
                            && !self
                                .seats
                                .iter()
                                .enumerate()
                                .any(|(other, s)| other != player && s.opened == Some(pack))
                        {
                            actions.push(Inspect { source, pack });
                        }
                    }
                }
                Some(DraftAbility::TradeForExtra | DraftAbility::ExtraThenSkip) => {
                    if let (Some(i), Some(limit)) = (seat.opened, seat.before_pick)
                        && source < limit
                    {
                        actions.extend(
                            (0..self.packs[i].cards.len()).map(|pick| Additional { source, pick }),
                        );
                    }
                }
                _ => {}
            }
        }
        actions
    }

    pub fn apply_index(&mut self, player: usize, index: usize) -> bool {
        let Some(&action) = self.actions(player).get(index) else {
            return false;
        };
        self.commit(player, action);
        true
    }
    pub fn apply(&mut self, player: usize, action: DraftAction) -> bool {
        if !self.actions(player).contains(&action) {
            return false;
        }
        self.commit(player, action);
        true
    }

    fn commit(&mut self, player: usize, action: DraftAction) {
        use DraftAction::*;
        let seat = &mut self.seats[player];
        match action {
            Open => seat.opened = seat.queue.pop_front(),
            Look(take) => {
                let card = seat
                    .optional
                    .pop_front()
                    .unwrap_or_else(|| unreachable!("checked draft action"));
                if take {
                    seat.looks.push(card);
                }
            }
            WatchPlayer {
                source,
                player: other,
            } => {
                seat.pool[source]
                    .as_mut()
                    .unwrap_or_else(|| unreachable!("checked draft action"))
                    .1 = false;
                self.seats[other].watch.push(player);
            }
            Inspect { source, pack } => {
                seat.pool[source]
                    .as_mut()
                    .unwrap_or_else(|| unreachable!("checked draft action"))
                    .1 = false;
                seat.looks.push(DraftLook::Pack {
                    pack,
                    cards: self.packs[pack].cards.clone(),
                });
            }
            Pick(pick) => {
                seat.before_pick = Some(seat.pool.len());
                self.take(player, pick);
            }
            Additional { source, pick } => {
                let (card, _) =
                    seat.pool[source].unwrap_or_else(|| unreachable!("checked draft action"));
                if ability(card) == Some(DraftAbility::TradeForExtra) {
                    seat.pool[source] = None;
                    // Return the source after selecting its replacement. It
                    // will be a normal pick when this pack reaches a new seat.
                    self.take(player, pick);
                    self.seats[player].returned.push(card);
                } else {
                    seat.pool[source] = Some((card, false));
                    seat.skip += 1;
                    self.take(player, pick);
                }
            }
            Pass => {
                let pack = seat
                    .opened
                    .take()
                    .unwrap_or_else(|| unreachable!("checked draft action"));
                if seat.before_pick.take().is_none() {
                    seat.skip -= 1;
                }
                self.packs[pack].cards.append(&mut seat.returned);
                let seats = self.seats.len();
                if !self.packs[pack].cards.is_empty() {
                    let direction = if self.round.is_multiple_of(2) {
                        1
                    } else {
                        seats - 1
                    };
                    self.seats[(player + direction) % seats]
                        .queue
                        .push_back(pack);
                }
                if self
                    .seats
                    .iter()
                    .all(|s| s.opened.is_none() && s.queue.is_empty())
                {
                    self.round += 1;
                    if self.round * seats < self.packs.len() {
                        self.deal();
                    }
                }
            }
        }
    }

    fn take(&mut self, player: usize, pick: usize) {
        let i = self.seats[player]
            .opened
            .unwrap_or_else(|| unreachable!("checked draft action"));
        let pack = &mut self.packs[i];
        let card = pack.cards.remove(pick);
        for observer in pack.watch.drain(..) {
            self.seats[observer]
                .optional
                .push_back(DraftLook::PackPick { pack: i, card });
        }
        for observer in std::mem::take(&mut self.seats[player].watch) {
            self.seats[observer]
                .looks
                .push(DraftLook::PlayerPick { player, card });
        }
        let ability = ability(card);
        if ability.is_some() {
            self.reveals.push((player, card));
        }
        let spy = ability == Some(DraftAbility::RevealAndWatchPack);
        if spy {
            pack.watch.push(player);
        }
        self.seats[player]
            .pool
            .push(Some((card, ability.is_some() && !spy)));
    }
}
