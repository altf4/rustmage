//! Resolution-time Bolster recipients and following battlefield batches.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const FIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Bolster(AmountValue::Fixed(2)),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
const DYNAMIC: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(1),
            Instruction::Bolster(AmountValue::Stat(StatValue::ControllerHandSize)),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
const ADD_COUNTER: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::CountersPlacedByController,
        )],
    }],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_recipient(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

#[test]
fn bolster_uses_current_signed_toughness_and_forces_a_unique_recipient() {
    const SIGNED: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 0, -3),
                Instruction::Bolster(AmountValue::Fixed(2)),
            ],
        ),
        ..CardRules::EMPTY
    };
    let fixed = Card::from_name("Opt").unwrap();
    let signed = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[(fixed, &FIXED), (signed, &SIGNED)]);
    let player = Player::P0;
    for owned in [false, true] {
        let mut game = scenario(player);
        let opposing = put(
            &mut game,
            player.other(),
            "Slippery Bogle",
            Zone::Battlefield,
        );
        let spell = spawn(&mut game, player, fixed, Zone::Hand);
        let legal = owned.then(|| put(&mut game, player, "Grizzly Bears", Zone::Battlefield));
        let higher = owned.then(|| put(&mut game, player, "Aegis Turtle", Zone::Battlefield));
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 0);
        if let (Some(legal), Some(higher)) = (legal, higher) {
            assert_eq!(game.counter_count(legal, CounterKind::PlusOne), 2);
            assert_eq!(game.counter_count(higher, CounterKind::PlusOne), 0);
            assert_eq!(
                game.state.objects[legal as usize]
                    .turn_history
                    .targeted_by(),
                0
            );
        }
    }

    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let spell = spawn(&mut game, player, signed, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.stats(first).toughness, 1);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(other, CounterKind::PlusOne), 0);
}

#[test]
fn tied_bolster_freezes_the_amount_and_resumes_after_counter_replacement() {
    let spell = Card::from_name("Opt").unwrap();
    let additive = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &DYNAMIC), (additive, &ADD_COUNTER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Slippery Bogle", Zone::Battlefield);
    let second = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let existing = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let wrong_marker = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let noncreature = put(&mut game, player, "Forest", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let add = spawn(&mut game, player, additive, Zone::Battlefield);
    let double = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let secret = put(&mut game, player, "Shock", Zone::Hand);
    for id in [existing, noncreature, opposing] {
        game.set_counters(id, Counters::of(CounterKind::PlusOne, 1));
    }
    game.set_counters(wrong_marker, Counters::of(CounterKind::Charge, 1));
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);

    let expected = [game.object_ref(first), game.object_ref(second)];
    for viewer in [player, player.other()] {
        let observation = game.observe(viewer);
        let choice = observation.effect_choice.unwrap();
        assert_eq!(choice.candidates, expected);
        assert!(!choice.optional);
        assert_eq!(choice.required[player.index()], 1);
        assert_eq!(
            choice.kind,
            EffectChoiceKind::CountersOnChosenPermanent {
                kind: CounterKind::PlusOne,
                amount: 2,
            }
        );
        if viewer == player.other() {
            assert!(!observation.objects.iter().any(|object| object.id == secret));
        }
    }
    reject(&mut game, Action::DeclineEffectPayment);
    for wrong in [existing, noncreature, opposing] {
        let wrong = choose_recipient(&game, wrong);
        reject(&mut game, wrong);
    }
    let selected = choose_recipient(&game, first);
    let last = choose_recipient(&game, second);
    check_partial_menu(&game, &selected);
    assert_eq!(
        game.legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseEffectObject { .. }))
            .collect::<Vec<_>>(),
        [selected.clone(), last]
    );
    act(&mut game, selected);
    assert!(game.observe(player).replacement_choice.is_some());
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 0);
    assert!(!game.keywords(existing).contains(Keywords::TRAMPLE));
    let provider = game.object_ref(add);
    act(
        &mut game,
        Action::ChooseReplacement {
            source: provider,
            ability: 0,
        },
    );
    if game.observe(player).replacement_choice.is_some() {
        let provider = game.object_ref(double);
        act(
            &mut game,
            Action::ChooseReplacement {
                source: provider,
                ability: 0,
            },
        );
    }
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 6);
    for creature in [first, existing] {
        assert!(game.keywords(creature).contains(Keywords::TRAMPLE));
    }
    for excluded in [second, wrong_marker, noncreature, opposing] {
        assert!(!game.keywords(excluded).contains(Keywords::TRAMPLE));
    }
    assert_eq!(
        game.state.objects[first as usize]
            .turn_history
            .targeted_by(),
        0
    );
}

#[test]
fn zero_bolster_still_resolves_the_tied_choice_without_placing_a_counter() {
    const ZERO: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::Bolster(AmountValue::Stat(StatValue::ControllerHandSize)),
                Instruction::gain_life(1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &ZERO)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Runeclaw Bear", Zone::Battlefield);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    let choice = game.observe(player).effect_choice.unwrap();
    assert_eq!(
        choice.candidates,
        [game.object_ref(first), game.object_ref(second)]
    );
    assert_eq!(
        choice.kind,
        EffectChoiceKind::CountersOnChosenPermanent {
            kind: CounterKind::PlusOne,
            amount: 0,
        }
    );
    let selected = choose_recipient(&game, second);
    act(&mut game, selected);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn toughness_filtered_batches_freeze_the_current_controlled_creatures() {
    const SIGHT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::ToughnessAtLeast(4)],
                effect: BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 2,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::VIGILANCE,
                },
            }],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Slippery Bogle", Zone::Battlefield);
    let small = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let threshold = put(&mut game, player, "Vine Trellis", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Aegis Turtle", Zone::Battlefield);
    let grow = put(&mut game, player, "Giant Growth", Zone::Hand);
    let later = put(&mut game, player, "Aegis Turtle", Zone::Hand);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, grow, Some(Target::Card(first)));
    settle(&mut game);
    cast(&mut game, spell, None);
    settle(&mut game);
    cast(&mut game, later, None);
    settle(&mut game);
    assert_eq!(game.stats(first).toughness, 6);
    assert_eq!(game.stats(threshold).toughness, 6);
    for creature in [first, threshold] {
        assert!(game.keywords(creature).contains(Keywords::VIGILANCE));
    }
    for excluded in [small, opposing, later] {
        assert!(!game.keywords(excluded).contains(Keywords::VIGILANCE));
    }
}
