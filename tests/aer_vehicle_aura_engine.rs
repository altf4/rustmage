//! A Vehicle-only Aura animation applies in the type layer.
use crate::support::*;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const AERIAL: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 2,
    },
    keywords: Keywords::FLYING,
};
const SIEGE: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 3,
        toughness: 0,
    },
    keywords: Keywords::FIRST_STRIKE,
};

const VEHICLE_ANIMATION: StaticAbilityGroup = StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Type,
    fragments: &[StaticAbilityFragment::AttachedCharacteristics(
        &AttachedCharacteristics {
            name: None,
            form: PermanentForm::AddCreatureIfVehicle,
            creature_types: &[],
            colors: &[],
            base: None,
        },
    )],
};

const AERIAL_RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
        TargetRule::CreatureOrVehicle { relation: -1 },
    ))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: AERIAL,
    }),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Vehicle"),
        ..CardExtras::EMPTY
    },
    static_groups: &[
        VEHICLE_ANIMATION,
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentStats(AERIAL.stats),
                StaticAbilityFragment::AttachmentKeywords(AERIAL.keywords),
            ],
        },
    ],
    ..CardRules::EMPTY
};

const SIEGE_RULES: CardRules = CardRules {
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: SIEGE,
    }),
    static_groups: &[
        VEHICLE_ANIMATION,
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentStats(SIEGE.stats),
                StaticAbilityFragment::AttachmentKeywords(SIEGE.keywords),
            ],
        },
    ],
    ..AERIAL_RULES
};

fn cast_attach(game: &mut Game, aura: CardId, recipient: CardId) {
    cast(game, aura, Some(Target::Card(recipient)));
    settle(game);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn begin_combat(game: &mut Game) {
    for _ in 0..8 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("did not enter combat");
}

#[test]
fn aerial_modification_turns_an_uncrewed_vehicle_into_a_flying_attacker() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AERIAL_RULES)]);
    let mut game = scenario(P);
    let vehicle = put(&mut game, P, "Cultivator's Caravan", Zone::Battlefield);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut game, P, aura, Zone::Hand);
    let answer = put(&mut game, Q, "Disenchant", Zone::Hand);
    let mana = [
        put(&mut game, Q, "Plains", Zone::Battlefield),
        put(&mut game, Q, "Plains", Zone::Battlefield),
    ];

    assert_eq!(game.current_kinds(vehicle) & 17, 16);
    act(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, target(artifact));
    let mut ordinary = game.clone();
    act(&mut ordinary, target(creature));
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(ordinary.current_kinds(creature) & 17, 1);
    assert_eq!(stats(&ordinary, creature), (5, 5));
    assert!(ordinary.keywords(creature).contains(Keywords::FLYING));

    act(&mut game, target(vehicle));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.current_kinds(vehicle) & 17, 17);
    assert!(game.has_subtype(vehicle, "Vehicle"));
    assert_eq!(stats(&game, vehicle), (7, 7));
    assert!(game.keywords(vehicle).contains(Keywords::FLYING));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: vehicle });
    act(&mut game, Action::FinishAttackers);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attack| attack.card == vehicle)
    );
    act(&mut game, Action::Pass);
    for card in mana {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, answer, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.current_kinds(vehicle) & 17, 16);
    assert!(
        game.state
            .attackers
            .iter()
            .all(|attack| attack.card != vehicle)
    );
    assert!(!game.keywords(vehicle).contains(Keywords::FLYING));
}

#[test]
fn siege_modification_does_not_keep_a_former_vehicle_animated() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &SIEGE_RULES)]);
    let mut game = scenario(P);
    let vehicle = put(&mut game, P, "Cultivator's Caravan", Zone::Battlefield);
    let containment = put(&mut game, P, "Minimus Containment", Zone::Hand);
    let karn = put(&mut game, P, "Karn, the Great Creator", Zone::Battlefield);
    game.add_counter(karn, CounterKind::Loyalty, 5);
    let source = spawn(&mut game, P, aura, Zone::Hand);

    let mut later = game.clone();
    cast_attach(&mut later, source, vehicle);
    assert_eq!(later.current_kinds(vehicle) & 17, 17);
    assert_eq!(stats(&later, vehicle), (8, 5));
    assert!(later.keywords(vehicle).contains(Keywords::FIRST_STRIKE));
    let mut replaces_artifact_type = later.clone();
    let stars = put(
        &mut replaces_artifact_type,
        P,
        "One with the Stars",
        Zone::Hand,
    );
    cast_attach(&mut replaces_artifact_type, stars, vehicle);
    assert_eq!(replaces_artifact_type.current_kinds(vehicle), 32);
    assert!(!replaces_artifact_type.has_subtype(vehicle, "Vehicle"));
    assert_eq!(
        replaces_artifact_type.object_view(source).zone,
        Zone::Graveyard
    );

    cast_attach(&mut later, containment, vehicle);
    assert!(!later.has_subtype(vehicle, "Vehicle"));
    assert_eq!(later.current_kinds(vehicle) & 17, 16);
    assert_eq!(later.object_view(source).zone, Zone::Graveyard);

    cast_attach(&mut game, containment, vehicle);
    assert!(game.has_subtype(vehicle, "Treasure"));
    assert!(!game.has_subtype(vehicle, "Vehicle"));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: karn,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, target(vehicle));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.current_kinds(vehicle) & 17, 17);
    cast_attach(&mut game, source, vehicle);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(stats(&game, vehicle), (6, 3));

    let next_turn = game.state.turn + 2;
    for _ in 0..64 {
        if game.state.turn == next_turn && game.state.active == P {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_eq!(game.state.turn, next_turn);
    assert_eq!(game.state.active, P);
    assert_eq!(game.current_kinds(vehicle) & 17, 16);
    assert!(game.has_subtype(vehicle, "Treasure"));
    assert!(!game.has_subtype(vehicle, "Vehicle"));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}
