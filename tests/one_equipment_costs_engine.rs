//! Equipment and target-sensitive cost reductions in the actual payment window.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT_SPELL_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Equipment"),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const ASPIRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(
                0,
                EQUIPMENT_SPELL_REDUCTION,
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EquipmentAbilityTargetReduction(1)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[EQUIPMENT_SPELL_REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const CONTROLLED: TargetSpec = TargetSpec::one(TargetRule::creature_you_control());
const BASE: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const ONE: Mana = [0, 0, 0, 0, 0, 1];
const EQUIPMENT: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const BOTH: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[Instruction::Tap],
            ..BASE
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 1, 0, 0],
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(CONTROLLED),
            program: &[Instruction::AttachSource],
            sorcery: true,
            ..BASE
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..BASE
        },
    ],
    extras: &CardExtras {
        equipment: Some(EQUIPMENT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const WHIP: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OtherEquipActivationReduction(1)],
    }],
    ..BOTH
};
const MULTI: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Groups(&[CONTROLLED, CONTROLLED]),
        program: &[
            Instruction::Tap,
            Instruction::SelectGroup(1),
            Instruction::Tap,
        ],
        ..BASE
    }],
    ..BOTH
};
const FUELING_ASPIRANT: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(ONE))],
        ..BASE
    }],
    ..ASPIRANT
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn the_target_discount_applies_to_non_equip_abilities_of_live_controlled_equipment() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ASPIRANT),
        (card("Swiftfoot Boots"), &BOTH),
        (card("Prophetic Prism"), &BOTH),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let aspirant = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let other_aspirant = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let non_equipment = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
        game.state.players[player.index()].mana = ONE;

        reject(&mut game, activate(non_equipment, 0));
        let mut untargeted_branch = game.clone();
        act(
            &mut untargeted_branch,
            Action::Activate {
                card: equipment,
                ability: 2,
                target: None,
                payment: ONE,
                counter_payment: Counters::default(),
            },
        );
        settle(&mut untargeted_branch);
        assert_eq!(untargeted_branch.state.players[player.index()].mana, [0; 6]);

        let mut silenced = game.clone();
        let exact = silenced.object_ref(aspirant);
        silenced.remove_abilities_exact(&[exact], exact, player, AnimationDuration::Permanent);
        reject(&mut silenced, activate(equipment, 0));
        let direct = Action::Activate {
            card: equipment,
            ability: 0,
            target: Some(Target::Card(aspirant)),
            payment: ONE,
            counter_payment: Counters::default(),
        };
        let mut direct_branch = game.clone();
        act(&mut direct_branch, direct);
        settle(&mut direct_branch);
        assert!(direct_branch.object_view(aspirant).tapped);

        act(&mut game, activate(equipment, 0));
        reject(&mut game, target(ordinary));
        reject(&mut game, target(other_aspirant));
        let action = target(aspirant);
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let checkpoint = game.snapshot();
        let mut raw = game.clone();
        act(&mut raw, action);
        game.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
        pay(&mut game);
        settle(&mut game);
        assert!(game.object_view(aspirant).tapped);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        game.restore(&checkpoint).unwrap();
        assert_eq!(
            game.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );

        let mut cast_game = scenario(player);
        put(&mut cast_game, player, "Grizzly Bears", Zone::Battlefield);
        let boots = put(&mut cast_game, player, "Swiftfoot Boots", Zone::Hand);
        let prism = put(&mut cast_game, player, "Prophetic Prism", Zone::Hand);
        cast_game.state.players[player.index()].mana = ONE;
        reject(&mut cast_game, Action::AnnounceCast { card: prism });
        act(&mut cast_game, Action::AnnounceCast { card: boots });
        assert_eq!(cast_game.mana_payment_domain().unwrap().generic, 1);
        pay(&mut cast_game);
        settle(&mut cast_game);
        assert_eq!(cast_game.object_view(boots).zone, Zone::Battlefield);
    }
}

#[test]
fn other_equip_reduction_uses_the_activator_and_combines_with_the_target_discount() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ASPIRANT),
        (card("Short Bow"), &WHIP),
        (card("Swiftfoot Boots"), &BOTH),
        (card("Prophetic Prism"), &BOTH),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let enemy_whip = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
        let other = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let non_equipment = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
        let aspirant = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Battlefield);

        let discount = |game: &Game, actor, source, ability| {
            game.item_activation_discount(&game.activation_packet(actor, source, ability))
                .ordinary
        };
        assert_eq!(discount(&game, player, source, 1), 0);
        assert_eq!(discount(&game, player, other, 0), 0);
        assert_eq!(discount(&game, player, non_equipment, 1), 0);
        assert_eq!(discount(&game, player, other, 1), 1);
        assert_eq!(discount(&game, opponent, other, 1), 1);
        game.move_object(enemy_whip, Zone::Graveyard);
        assert_eq!(discount(&game, opponent, other, 1), 0);

        game.state.players[player.index()].mana = [1, 0, 0, 1, 0, 1];
        reject(&mut game, activate(source, 1));
        act(&mut game, activate(other, 1));
        reject(&mut game, target(ordinary));
        act(&mut game, target(aspirant));
        assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.object_view(other).attached_to,
            Some(game.object_ref(aspirant))
        );

        game.state.players[player.index()].mana = ONE;
        reject(&mut game, activate(other, 1));
    }
}

#[test]
fn distinct_targets_each_reduce_once_even_across_multiple_target_occurrences() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ASPIRANT),
        (card("Swiftfoot Boots"), &MULTI),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let one = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let ordinary = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    game.state.players[player.index()].mana = ONE;
    reject(&mut game, activate(equipment, 0));
    let two = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);

    act(&mut game, activate(equipment, 0));
    reject(&mut game, target(ordinary));
    act(&mut game, target(one));
    reject(&mut game, target(one));
    reject(&mut game, target(ordinary));
    act(&mut game, target(two));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(one).tapped);
    assert!(game.object_view(two).tapped);
}

#[test]
fn the_declared_discount_stays_locked_if_its_recipient_pays_a_mana_cost() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FUELING_ASPIRANT),
        (card("Swiftfoot Boots"), &BOTH),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let aspirant = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, activate(equipment, 0));
    act(&mut game, target(aspirant));
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == aspirant),
    );
    if game.state.mana_announcement_stack.is_some() {
        pay(&mut game);
    }
    assert_eq!(game.object_view(aspirant).zone, Zone::Graveyard);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
