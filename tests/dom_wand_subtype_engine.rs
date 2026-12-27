//! Exact effective and departure subtype checks on an Equipment-granted ability.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules, one},
    cards::*,
    engine::*,
};

const WAND: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: PLANESWALKER_KIND as u8,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
            ])),
            program: &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Wizard",
                    skip: 2,
                },
                Instruction::Damage(2),
                Instruction::Skip(1),
                Instruction::Damage(1),
            ],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::AttachSource],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn equip_and_activate(game: &mut Game, equipment: CardId, bearer: CardId, player: Player) {
    act(
        game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    choose_target(game, Target::Card(bearer));
    pay(game);
    settle(game);
    let bearer_ref = game.object_ref(bearer);
    let grantor = game.object_ref(equipment);
    assert_eq!(game.object_view(equipment).attached_to, Some(bearer_ref));
    act(
        game,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    choose_target(game, Target::Player(player.other()));
    pay(game);
    assert!(game.object_view(bearer).tapped);
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .source_identity()
            .unwrap()
            .0,
        bearer_ref,
    );
}

#[test]
fn wand_damage_reads_a_live_kindred_wizard_after_its_animation_ends() {
    let equipment = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &WAND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, equipment, Zone::Battlefield);
    let core = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    let glyph = put(&mut game, player, "Zoetic Glyph", Zone::Hand);
    let bounce = put(&mut game, player, "Disperse", Zone::Hand);
    let core_ref = game.object_ref(core);
    cast(&mut game, glyph, Some(Target::Card(core)));
    settle(&mut game);
    assert!(game.object_view(core).is_creature());
    assert!(game.object_view(core).has_subtype("Wizard"));
    equip_and_activate(&mut game, wand, core, player);

    cast(&mut game, bounce, Some(Target::Card(glyph)));
    pass_pair(&mut game);
    assert_eq!(game.object_ref(core), core_ref);
    assert!(!game.object_view(core).is_creature());
    assert!(game.object_view(core).has_subtype("Wizard"));
    assert_eq!(game.state.players[player.other().index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn wand_damage_reads_a_departed_wizards_post_activation_subtype() {
    let equipment = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &WAND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, equipment, Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let core = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    let copy = put(&mut game, player, "True Polymorph", Zone::Hand);
    let bounce = put(&mut game, player, "Disperse", Zone::Hand);
    let bearer_ref = game.object_ref(bear);
    assert!(!game.object_view(bear).has_subtype("Wizard"));
    equip_and_activate(&mut game, wand, bear, player);

    announce(&mut game, copy, &[Target::Card(bear), Target::Card(core)]);
    pass_pair(&mut game);
    assert_eq!(game.object_ref(bear), bearer_ref);
    assert!(!game.object_view(bear).is_creature());
    assert!(game.object_view(bear).has_subtype("Wizard"));
    cast(&mut game, bounce, Some(Target::Card(bear)));
    pass_pair(&mut game);
    assert_ne!(game.object_ref(bear), bearer_ref);
    assert_eq!(game.object_view(bear).zone, Zone::Hand);
    assert!(!game.object_view(bear).has_subtype("Wizard"));
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}
