//! Target-dependent spell costs and cast/target event dispatch.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const STRIVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn strive_keeps_affordable_prefixes_when_more_targets_require_colored_mana() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &STRIVE)]);
    let mut game = scenario(P);
    let hinata = put(&mut game, P, "Hinata, Dawn-Crowned", Zone::Battlefield);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let card = spawn(&mut game, P, opt, Zone::Hand);
    // The generic reduction can pay all generic mana up to two targets.
    // A third target needs another blue and another generic mana.
    for count in 1..=2 {
        let mut branch = game.clone();
        branch.state.players[P.index()].mana = [0, count, 0, 0, 0, 0];
        act(&mut branch, Action::AnnounceCast { card });
        let mut zero = branch.clone();
        act(&mut zero, Action::FinishTargets);
        pay(&mut zero);
        settle(&mut zero);
        assert_eq!(zero.state.players[P.index()].mana[1], count - 1);
        act(&mut branch, choose(first));
        reject(&mut branch, choose(first));
        if count == 2 {
            act(&mut branch, choose(second));
        } else {
            reject(&mut branch, choose(second));
        }
        reject(&mut branch, choose(hinata));
        act(&mut branch, Action::FinishTargets);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.state.players[P.index()].mana, [0; 6]);
        assert!(branch.object_view(first).tapped);
        assert_eq!(branch.object_view(second).tapped, count == 2);
        assert!(!branch.object_view(hinata).tapped);
    }
}
