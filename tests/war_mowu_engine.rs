//! Exact self-counter replacement on entry, during play and in funding projections.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
        *,
    },
};

const INCREASE: ReplacementSpec = ReplacementSpec::SelfCounters {
    kind: CounterKind::PlusOne,
    factor: 1,
    add: 1,
};

const MOWU: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, INCREASE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[INCREASE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ENTER_WITH_COUNTERS: CardRules = CardRules {
    enters: InitialCounters {
        plus_one: 2,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    ..MOWU
};

const ADD_TO_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 2,
            max: 2,
        }),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 0,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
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
fn the_entering_creature_chooses_its_own_replacement_order_before_it_enters() {
    let card = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(card, &ENTER_WITH_COUNTERS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let entrant = spawn(&mut game, player, card, Zone::Hand);
        let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
        cast(&mut game, entrant, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        assert_eq!(game.semantic_actor(), Some(player));
        assert_eq!(game.object_view(entrant).zone, Zone::Stack);
        let entrant_source = game.object_ref(entrant);
        let choice = game.observe(player).replacement_choice.unwrap();
        assert_eq!(choice.object, Some(entrant_source));
        assert_eq!(choice.effects.len(), 2);
        let add = Action::ChooseReplacement {
            source: entrant_source,
            ability: 0,
        };
        let double = Action::ChooseReplacement {
            source: game.object_ref(doubler),
            ability: 1,
        };
        let checkpoint = game.snapshot();
        let add_index = game
            .legal_actions()
            .iter()
            .position(|action| action == &add)
            .unwrap();
        act(&mut game, add);
        assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 6);
        let raw = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), add_index)
            .unwrap();
        assert!(game.snapshot() == raw);

        game.restore(&checkpoint).unwrap();
        act(&mut game, double);
        assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 5);
        assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
        assert_ne!(game.object_ref(entrant), entrant_source);
    }
}

#[test]
fn opposing_placements_and_funding_only_increase_the_matching_exact_recipient() {
    let mowu = Card::from_name("Grizzly Bears").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(mowu, &MOWU), (spell, &ADD_TO_BOTH)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        let recipient = spawn(&mut game, caster.other(), mowu, Zone::Battlefield);
        let unrelated = put(&mut game, caster.other(), "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut game, caster, spell, Zone::Hand);
        let goal = FundingGoal {
            actor: caster,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        let projected = FundingState::from_game(&game, &goal);
        assert!(projected.visit_mana_source_counter_placement(
            game.object_ref(recipient),
            Some((CounterKind::PlusOne, 2)),
            true,
            &mut |world| {
                assert_eq!(world.counter_count(recipient, CounterKind::PlusOne), 3);
                assert_eq!(world.counter_count(unrelated, CounterKind::PlusOne), 0);
                true
            },
        ));

        announce(
            &mut game,
            spell,
            &[Target::Card(recipient), Target::Card(unrelated)],
        );
        settle(&mut game);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 3);
        assert_eq!(game.counter_count(unrelated, CounterKind::PlusOne), 2);
        for object in [recipient, unrelated] {
            assert_eq!(game.counter_count(object, CounterKind::Charge), 1);
        }
    }
}
