//! Equip planeswalker grants a resolving attachment permission and live type change.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn equip_targets(kinds: u16) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))
}

const EQUIP: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        generic: 3,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: equip_targets(1),
    program: &[Instruction::AttachSource],
    sorcery: true,
    once_per_turn: false,
};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::CreatureWithoutPlaneswalker,
                    creature_types: &[],
                    colors: &[],
                    base: None,
                },
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentStatsByRecipientStat {
                value: StatValue::SourceTotalCounters,
                factor: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
    ],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                ..EQUIP.cost
            },
            targets: equip_targets(64),
            program: &[Instruction::EquipPlaneswalker],
            ..EQUIP
        },
        EQUIP,
    ],
    ..CardRules::EMPTY
};

fn activate(source: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn equip_planeswalker_keeps_other_types_and_loyalty_and_counter_modifiers() {
    let equipment = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, equipment, Zone::Battlefield);
    let jace = put(
        &mut game,
        player,
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    let opposing = put(
        &mut game,
        player.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.add_counter(opposing, CounterKind::Loyalty, 3);
    game.add_counter(jace, CounterKind::Loyalty, 3);
    game.add_counter(jace, CounterKind::Time, 2);
    game.add_counter(jace, CounterKind::PlusOne, 1);
    game.add_counter(creature, CounterKind::Shield, 1);
    let walker = game.object_ref(jace);
    game.add_characteristics_to(
        &[walker],
        CharacteristicAddition {
            card_types: 16,
            creature_types: &[],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
    assert!(game.object_view(jace).has_subtype("Jace"));
    assert!(!game.equipment_can_attach(game.object_ref(source), walker));
    act(&mut game, activate(source, 0));
    reject(&mut game, target(creature));
    reject(&mut game, target(opposing));

    let before_target = game.clone();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == target(jace))
        .unwrap();
    let mut indexed = before_target;
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, target(jace));
    assert_eq!(game.snapshot(), indexed.snapshot());
    let mut absent = game.clone();
    pay(&mut absent);
    absent.move_object(jace, Zone::Exile);
    settle(&mut absent);
    assert_eq!(absent.object_view(source).attached_to, None);

    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).attached_to, Some(walker));
    let view = game.object_view(jace);
    assert_eq!(view.kinds & (1 | 16 | 64), 1 | 16);
    assert_eq!(view.colors, 2);
    assert!(!view.has_subtype("Jace"));
    assert_eq!(stats(&game, jace), (7, 7));

    act(&mut game, activate(jace, 0));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 4);
    assert_eq!(stats(&game, jace), (8, 8));

    act(&mut game, activate(source, 1));
    act(&mut game, target(creature));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(source).attached_to,
        Some(game.object_ref(creature))
    );
    let restored = game.object_view(jace);
    assert_eq!(restored.kinds & (1 | 16 | 64), 16 | 64);
    assert!(restored.has_subtype("Jace"));
    assert_eq!(stats(&game, creature), (3, 3));
}

#[test]
fn equip_planeswalker_preserves_an_existing_base_setting_animation() {
    let equipment = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, equipment, Zone::Battlefield);
    let jace = put(
        &mut game,
        player,
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    game.add_counter(jace, CounterKind::Loyalty, 3);
    let walker = game.object_ref(jace);
    game.change_object_form(
        walker,
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Wizard"]),
            base: Some((2, 5)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    act(&mut game, activate(source, 0));
    act(&mut game, target(jace));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(jace).has_subtype("Wizard"));
    assert_eq!(stats(&game, jace), (5, 8));

    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(jace).kinds & (1 | 64), 1 | 64);
    assert!(game.object_view(jace).has_subtype("Jace"));
    assert_eq!(stats(&game, jace), (2, 5));
}
