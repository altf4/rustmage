use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsLegendaryCreatureOfColor(ChoiceColor::Green),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(
            EntryPredicate::CreaturePowerEqualsToughness,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn tapped_land_checks_all_characteristics_on_one_controlled_permanent() {
    let _rules = fixture_rules::activate(&[(Card::Island, &LAND)]);
    for (legend, controller, tapped) in [
        ("Thrun, Breaker of Silence", Player::P0, false),
        ("Thrun, Breaker of Silence", Player::P1, true),
        ("Fblthp, Lost on the Range", Player::P0, true),
    ] {
        let p = Player::P0;
        let mut game = scenario(p);
        put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, controller, legend, Zone::Battlefield);
        let land = put(&mut game, p, "Island", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert_eq!(
            game.object_view(land).tapped,
            tapped,
            "{legend}, {controller:?}"
        );
    }
}

#[test]
fn entry_predicate_compares_both_effective_stats_of_a_creature() {
    let candy = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(candy, &OBSERVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, candy, Zone::Battlefield);
    for (name, expected_life) in [("Goblin Piker", 20), ("Grizzly Bears", 21)] {
        let entrant = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, entrant, None);
        for _ in 0..12 {
            if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
                break;
            }
            choose(&mut game, |a| {
                matches!(a, Action::PutTrigger { .. } | Action::Pass)
            });
        }
        assert_eq!(game.state.players[p.index()].life, expected_life);
    }
}

const REVEAL_LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealOrControlSubtype("Soldier"),
    ..CardRules::EMPTY
};

#[test]
fn a_private_hand_reveal_and_an_existing_subtype_are_independent_entry_conditions() {
    let _rules = fixture_rules::activate(&[(Card::Island, &REVEAL_LAND)]);
    let p = Player::P1;
    for (board, hand, reveal, tapped) in [
        (false, false, false, true),
        (false, true, false, true),
        (false, true, true, false),
        (true, false, false, false),
        (true, true, false, false),
        (true, true, true, false),
    ] {
        let mut game = scenario(p);
        let on_board = board.then(|| put(&mut game, p, "Earth Kingdom Soldier", Zone::Battlefield));
        let in_hand = hand.then(|| put(&mut game, p, "Earth Kingdom Soldier", Zone::Hand));
        let land = put(&mut game, p, "Island", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(matches!(game.state.pending, Pending::EntryBehold { .. }));
        if let Some(id) = on_board {
            let object = game.object_ref(id);
            reject(
                &mut game,
                Action::ChooseEntryBehold {
                    object: Some(object),
                },
            );
        }
        let hand_object = in_hand.map(|id| game.object_ref(id));
        let action = Action::ChooseEntryBehold {
            object: hand_object.filter(|_| reveal),
        };
        let saved = game.snapshot();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        indexed.apply_index(p, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(land).tapped, tapped);
        if let Some(object) = hand_object {
            assert_eq!(game.observe(p.other()).known_hand.contains(&object), reveal);
        }
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.state.pending, Pending::EntryBehold { player: p });
    }
}

const WOODLAND_FORM: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::AnimateTargetsWithSourceStats(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Treefolk"]),
            base: None,
            keywords: Keywords::HASTE,
            duration: AnimationDuration::Permanent,
        })],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_land_keeps_the_distinct_signed_stats_of_the_last_source_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WOODLAND_FORM)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pay(&mut game);
    game.state.objects[source as usize].growth.power = -3;
    game.state.objects[source as usize].growth.toughness = 2;
    game.move_object(source, Zone::Graveyard);
    game.move_object(source, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, land), (-1, 5));
    assert!(game.object_view(land).has_subtype("Treefolk"));
    assert!(game.object_view(land).keywords.contains(Keywords::HASTE));
    assert_ne!(game.object_view(land).kinds & 2, 0);
}
