//! Amonkhet damage and counter replacement rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DAMAGE_TO_COUNTERS: ReplacementSpec =
    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters;

const MAGE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DAMAGE_TO_COUNTERS)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DAMAGE_TO_COUNTERS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const INSULT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::DoubleControlledDamageThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposing_creature_gets_counters_instead_of_lifelink_deathtouch_damage() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let dealer = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let spell = put(&mut game, player, "Bite Down", Zone::Hand);

    let life = game.observe(player).players[player.index()].life;
    announce(
        &mut game,
        spell,
        &[Target::Card(dealer), Target::Card(recipient)],
    );
    settle(&mut game);

    assert_eq!(
        game.counter_count(recipient, CounterKind::MinusOne),
        2,
        "noncombat damage to the opposing creature must become counters"
    );
    assert_eq!(game.object_view(recipient).zone, Zone::Battlefield);
    assert_eq!(game.object_view(recipient).damage, 0);
    assert_eq!(game.observe(player).players[player.index()].life, life);
}

#[test]
fn resolved_damage_doublers_stack_for_their_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Divination").unwrap(), &INSULT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    for _ in 0..2 {
        let effect = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, effect, None);
        settle(&mut game);
        assert_eq!(game.object_view(effect).zone, Zone::Graveyard);
    }

    let life = game.observe(opponent).players[opponent.index()].life;
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    for _ in 0..2 {
        act(&mut game, Action::Pass);
    }
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseResolvedDamageReplacement { .. }))
    {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(
        game.observe(opponent).players[opponent.index()].life,
        life - 8,
        "each resolved effect doubles the controlled spell's damage once"
    );
}
