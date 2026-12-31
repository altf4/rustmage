//! Live declaration restrictions and costs used by Dragons of Tarkir.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const ASSASSIN: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::NO_GREATER_POWER_BLOCKERS,
    ..CardRules::EMPTY
};

const ZURGO: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBlockAttackersWithPowerAtLeast(
            2,
        )],
    }],
    ..CardRules::EMPTY
};

fn declare_attackers(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn attacker_and_blocker_power_restrictions_use_live_power_on_the_correct_side() {
    let zurgo = Card::from_name("Bear Cub").unwrap();
    let assassin = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(zurgo, &ZURGO), (assassin, &ASSASSIN)]);
    let mut game = scenario(P);
    let assassin = spawn(&mut game, P, assassin, Zone::Battlefield);
    let attacker_zurgo = spawn(&mut game, P, zurgo, Zone::Battlefield);
    let weaker = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let ordinary = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let equal = put(&mut game, Q, "Silvercoat Lion", Zone::Battlefield);
    let blocker_zurgo = spawn(&mut game, Q, zurgo, Zone::Battlefield);
    declare_attackers(&mut game, &[assassin, attacker_zurgo, weaker]);

    let block = |blocker, attacker| Action::Block { blocker, attacker };
    reject(&mut game, block(ordinary, assassin));
    assert!(game.legal_actions().contains(&block(equal, assassin)));
    assert!(
        game.legal_actions()
            .contains(&block(ordinary, attacker_zurgo))
    );
    reject(&mut game, block(blocker_zurgo, assassin));
    reject(&mut game, block(blocker_zurgo, attacker_zurgo));
    assert!(game.legal_actions().contains(&block(blocker_zurgo, weaker)));

    let mut buffed = game.clone();
    buffed.add_counter(assassin, CounterKind::PlusOne, 1);
    assert!(buffed.legal_actions().contains(&block(ordinary, assassin)));
    buffed.add_counter(weaker, CounterKind::PlusOne, 1);
    reject(&mut buffed, block(blocker_zurgo, weaker));

    let exact = game.object_ref(blocker_zurgo);
    game.remove_abilities_exact(&[exact], exact, Q, AnimationDuration::Permanent);
    let choice = block(blocker_zurgo, attacker_zurgo);
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    let mut fork = scenario(P);
    fork.restore(&before).unwrap();
    fork.apply_index(Q, fork.revision(), index).unwrap();
    assert_eq!(game.snapshot(), before);
    act(&mut game, choice);
    assert_eq!(game.snapshot(), fork.snapshot());
}
