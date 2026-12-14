use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "m21_cards_a/first.rs"]
mod first;
#[path = "m21_cards_a/fourth.rs"]
mod fourth;
#[path = "m21_cards_a/second.rs"]
mod second;
mod support;
#[path = "m21_cards_a/third.rs"]
mod third;
#[path = "m21_cards_a/walkers.rs"]
mod walkers;

fn candidate(game: &mut Game, player: Player, name: &str, zone: Zone) -> CardId {
    let card = Card::from_name(name).unwrap_or_else(|| panic!("missing card {name}"));
    support::spawn(game, player, card, zone)
}

fn pass_pair(game: &mut Game) {
    support::act(game, Action::Pass);
    support::act(game, Action::Pass);
}

fn announce_activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_announcement(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        support::act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        support::pay(game);
    }
}

fn advance_to(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if goal(game) {
            return;
        }
        if game.state.pending == Pending::Damage {
            let range = game.damage_assignment_range().unwrap();
            support::act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            support::choose(game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::PutTrigger { .. }
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                )
            });
        }
    }
    panic!("choice was not reached at {:?}", game.state.step);
}
