//! Exact named legendary animation with independent counter placement.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const AWAKEN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 9,
            },
            Instruction::AnimateTargetsAsNamedLegendary {
                name: "Vitu-Ghazi",
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((0, 0)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};

const NO_CREATURE_COUNTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};

const NO_LAND_COUNTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(2)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn cast_awakening(game: &mut Game, actor: Player, id: CardId) {
    let spell = put(game, actor, "Opt", Zone::Hand);
    cast(game, spell, Some(Target::Card(id)));
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn named_legendary_land_retains_types_abilities_and_its_original_copy_recipe() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &AWAKEN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let reference = game.object_ref(forest);
        let original = game.copiable_recipe(reference);
        game.change_object_form(
            reference,
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elf"]),
                base: Some((2, 2)),
                keywords: Keywords::VIGILANCE,
                duration: AnimationDuration::Permanent,
            },
            characteristic_layers::AnimationTypeMode::AddCreature,
        );
        act(&mut game, Action::TapMana { card: forest });
        cast_awakening(&mut game, player, forest);
        assert_eq!(game.state.pending, Pending::Priority);
        let awakened = game.object_view(forest);
        assert_eq!(awakened.name(), "Vitu-Ghazi");
        assert_eq!(awakened.kinds & 3, 3);
        assert!(awakened.has_subtype("Forest"));
        assert!(awakened.has_subtype("Elf"));
        assert!(awakened.has_subtype("Elemental"));
        assert!(
            awakened
                .keywords
                .contains(Keywords::HASTE.union(Keywords::VIGILANCE))
        );
        assert_eq!(awakened.colors, 0);
        assert!(awakened.tapped);
        assert!(ability_world::CharacteristicWorld::legendary(&game, forest));
        assert_eq!(game.counter_count(forest, CounterKind::PlusOne), 18);
        assert_eq!(stats(&game, forest), (18, 18));
        assert_eq!(game.copiable_recipe(reference), original);

        cast_awakening(&mut game, player, mountain);
        assert!(
            matches!(game.state.pending, Pending::Legend { player: chooser } if chooser == player)
        );
        let keep = Action::KeepLegend { object: reference };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == keep)
            .unwrap();
        let checkpoint = game.snapshot();
        act(&mut game, keep);
        let raw = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        let departed = game.object_view(mountain);
        assert_eq!(departed.zone, Zone::Graveyard);
        assert_eq!(departed.name(), "Mountain");

        game.finish_cleanup();
        let enduring = game.object_view(forest);
        assert_eq!(enduring.reference, reference);
        assert_eq!(enduring.name(), "Vitu-Ghazi");
        assert!(enduring.has_subtype("Elemental"));
        assert_eq!(game.counter_count(forest, CounterKind::PlusOne), 18);
        assert_eq!(game.copiable_recipe(reference), original);
    }
}

#[test]
fn the_counters_are_placed_on_the_land_before_the_creature_form_and_do_not_gate_it() {
    let source = named("Opt");
    let prohibition = named("Phyrexian Arena");
    for (rule, expected_zone) in [
        (&NO_CREATURE_COUNTERS, Zone::Battlefield),
        (&NO_LAND_COUNTERS, Zone::Graveyard),
    ] {
        let _rules = fixture_rules::activate(&[(source, &AWAKEN), (prohibition, rule)]);
        let player = Player::P1;
        let mut game = scenario(player);
        spawn(&mut game, player, prohibition, Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let exact = game.object_ref(land);
        cast_awakening(&mut game, player, land);
        assert_eq!(game.object_view(land).zone, expected_zone);
        let placements = game.observe(player).counter_placement_history;
        if expected_zone == Zone::Battlefield {
            assert_eq!(game.object_ref(land), exact);
            assert_eq!(game.object_view(land).name(), "Vitu-Ghazi");
            assert_eq!(game.counter_count(land, CounterKind::PlusOne), 9);
            assert!(placements.iter().any(|entry| {
                entry.recipient == CounterRecipient::Permanent(exact) && entry.amount == 9
            }));
        } else {
            assert!(
                !placements
                    .iter()
                    .any(|entry| { entry.recipient == CounterRecipient::Permanent(exact) })
            );
            assert_eq!(game.object_view(land).name(), "Forest");
        }
    }
}
