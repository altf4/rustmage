use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const INCREASE: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::Creature,
    kind: Some(CounterKind::PlusOne),
    effects_only: false,
    factor: 1,
    add: 1,
};
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(0, INCREASE)],
}];
const MENTOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    static_groups: STATIC,
    extras: &CardExtras {
        static_ability_groups: STATIC,
        replacement_effects: &[INCREASE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PLACEMENT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Charge,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn controlled_creature_replacement_applies_to_an_opposing_players_placement() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &MENTOR), (Card::Shock, &PLACEMENT)]);
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(opponent);
    spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
    let own = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    for (recipient, expected) in [(own, 2), (enemy, 1)] {
        let spell = spawn(&mut game, opponent, Card::Shock, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(recipient)));
        settle(&mut game);
        assert_eq!(
            game.counter_count(recipient, CounterKind::PlusOne),
            expected
        );
        assert_eq!(game.counter_count(recipient, CounterKind::Charge), 1);
    }
}

#[test]
fn an_active_mentor_can_modify_another_creatures_entry() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MENTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);

    let second = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 2);
}

#[test]
fn recipient_controller_selects_counter_replacement_order_with_owned_replay() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &MENTOR), (Card::Shock, &PLACEMENT)]);
    let player = Player::P0;
    let mut game = scenario(player.other());
    let mentor = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player.other(), Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(recipient)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));

    let checkpoint = game.snapshot();
    for (first, expected) in [(mentor, 4), (doubler, 3)] {
        let source = game.object_ref(first);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| {
                matches!(action, Action::ChooseReplacement { source: candidate, .. } if *candidate == source)
            })
            .unwrap();
        let raw_action = game.legal_actions()[index].clone();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, raw_action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        settle(&mut game);
        assert_eq!(
            game.counter_count(recipient, CounterKind::PlusOne),
            expected
        );
        assert_eq!(game.counter_count(recipient, CounterKind::Charge), 2);
        game.restore(&checkpoint).unwrap();
    }
}
