//! Discarding a card is a separate cost route for one equip ability.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const FLAIL: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
        program: &[
            Instruction::EquipDiscardAlternative,
            Instruction::AttachSource,
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const FIRST_EQUIP_FREE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FirstEquipZeroCost {
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
const TARGET_DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EquipTargetReduction(3)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn routes(game: &Game, player: Player) -> Vec<ActivationCostRoute> {
    game.observe(player)
        .cost_choices
        .into_iter()
        .map(|choice| choice.activation_route.unwrap())
        .collect()
}

fn choose_route(game: &mut Game, player: Player, route: ActivationCostRoute) {
    let cost = game
        .observe(player)
        .cost_choices
        .into_iter()
        .find(|choice| choice.activation_route == Some(route))
        .unwrap()
        .index;
    act(game, Action::ChooseActivationCost { cost });
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn discard_route_owns_the_hand_choice_and_commits_as_one_activation() {
    let _rules = fixture_rules::activate(&[(named("Short Bow"), &FLAIL)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let gear = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let foreign_hand = put(&mut game, other, "Opt", Zone::Hand);
        reject(&mut game, activate(gear));

        let first = put(&mut game, player, "Shock", Zone::Hand);
        let second = put(&mut game, player, "Opt", Zone::Hand);
        let first = game.object_ref(first);
        let second = game.object_ref(second);
        let foreign_hand = game.object_ref(foreign_hand);
        act(&mut game, activate(gear));
        assert_eq!(routes(&game, player), [ActivationCostRoute::DiscardCard]);
        assert!(routes(&game, other).is_empty());
        choose_route(&mut game, player, ActivationCostRoute::DiscardCard);
        reject(&mut game, target(enemy));
        act(&mut game, target(bearer));
        let cost = game.observe(player).additional_cost.unwrap();
        assert_eq!(cost.kind, EffectChoiceKind::Discard);
        assert_eq!(cost.candidates, [first, second]);
        assert!(game.observe(other).additional_cost.is_none());
        reject(
            &mut game,
            Action::ChooseAdditionalCost {
                object: foreign_hand,
            },
        );

        let mut second_choice = game.clone();
        act(
            &mut second_choice,
            Action::ChooseAdditionalCost { object: second },
        );
        act(&mut game, Action::ChooseAdditionalCost { object: first });
        assert_eq!(
            serde_json::to_value(game.observe(other)).unwrap(),
            serde_json::to_value(second_choice.observe(other)).unwrap()
        );
        assert_eq!(game.object_view(first.card).zone, Zone::Hand);
        assert!(!game.state.players[player.index()].equip_activated_this_turn);
        reject(&mut game, Action::TapMana { card: land });

        let pay = Action::PayCosts { payment: [0; 6] };
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == pay)
            .unwrap();
        let saved = game.snapshot();
        let mut raw = game.clone();
        let mut indexed = game;
        act(&mut raw, pay);
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        for branch in [&mut raw, &mut indexed] {
            assert_eq!(branch.object_view(first.card).zone, Zone::Graveyard);
            assert_eq!(branch.object_view(second.card).zone, Zone::Hand);
            assert!(branch.state.players[player.index()].equip_activated_this_turn);
            assert_eq!(
                branch.state.stack.last().unwrap().kind,
                StackKind::ActivatedAbility { ability: 0 }
            );
            assert_eq!(branch.object_view(gear).attached_to, None);
            settle(branch);
            assert_eq!(
                branch.object_view(gear).attached_to,
                Some(branch.object_ref(bearer))
            );
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        assert_eq!(indexed.object_view(first.card).zone, Zone::Hand);
    }
}

#[test]
fn equal_mana_totals_keep_their_own_routes_and_use_the_same_equip_history() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &FLAIL),
        (named("Bear Cub"), &FIRST_EQUIP_FREE),
        (named("Grizzly Bears"), &TARGET_DISCOUNT),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut root = scenario(player);
        root.state.players[player.index()].mana = [0; 6];
        let gear = put(&mut root, player, "Short Bow", Zone::Battlefield);
        let normal = put(&mut root, player, "Bear Cub", Zone::Battlefield);
        let discounted = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
        let hand = put(&mut root, player, "Shock", Zone::Hand);
        act(&mut root, activate(gear));
        assert_eq!(
            routes(&root, player),
            [
                ActivationCostRoute::Printed,
                ActivationCostRoute::FirstEquipZero,
                ActivationCostRoute::DiscardCard,
            ]
        );

        let mut printed = root.clone();
        choose_route(&mut printed, player, ActivationCostRoute::Printed);
        reject(&mut printed, target(normal));
        act(&mut printed, target(discounted));
        assert_eq!(printed.observe(player).payment_request.unwrap().generic, 0);
        assert!(printed.observe(player).additional_cost.is_none());
        pay(&mut printed);
        settle(&mut printed);
        assert_eq!(printed.object_view(hand).zone, Zone::Hand);
        assert_eq!(
            printed.object_view(gear).attached_to,
            Some(printed.object_ref(discounted))
        );
        act(&mut printed, activate(gear));
        assert_eq!(
            routes(&printed, player),
            [
                ActivationCostRoute::Printed,
                ActivationCostRoute::DiscardCard
            ],
        );

        let mut free = root.clone();
        choose_route(&mut free, player, ActivationCostRoute::FirstEquipZero);
        act(&mut free, target(normal));
        assert!(free.observe(player).additional_cost.is_none());
        pay(&mut free);
        settle(&mut free);
        assert_eq!(free.object_view(hand).zone, Zone::Hand);
        assert_eq!(
            free.object_view(gear).attached_to,
            Some(free.object_ref(normal))
        );

        choose_route(&mut root, player, ActivationCostRoute::DiscardCard);
        act(&mut root, target(normal));
        let object = root.object_ref(hand);
        act(&mut root, Action::ChooseAdditionalCost { object });
        assert_eq!(root.observe(player).payment_request.unwrap().generic, 0);
        pay(&mut root);
        settle(&mut root);
        assert_eq!(root.object_view(hand).zone, Zone::Graveyard);
        act(&mut root, activate(gear));
        assert_eq!(routes(&root, player), [ActivationCostRoute::Printed]);
    }
}

#[test]
fn a_named_increase_adds_mana_to_the_discard_route() {
    let _rules = fixture_rules::activate(&[(named("Short Bow"), &FLAIL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let gear = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let first = put(&mut game, player, "Forest", Zone::Battlefield);
        let hand = put(&mut game, player, "Shock", Zone::Hand);
        let tax = put(
            &mut game,
            player.other(),
            "Skyseer's Chariot",
            Zone::Battlefield,
        );
        game.set_entry_value(
            game.object_ref(tax),
            EntryChoiceValue::CardName(rustmage_core::CardName::from_name("Short Bow").unwrap()),
        );
        reject(&mut game, activate(gear));
        let second = put(&mut game, player, "Forest", Zone::Battlefield);
        act(&mut game, activate(gear));
        assert_eq!(routes(&game, player), [ActivationCostRoute::DiscardCard]);
        choose_route(&mut game, player, ActivationCostRoute::DiscardCard);
        act(&mut game, target(bearer));
        let object = game.object_ref(hand);
        act(&mut game, Action::ChooseAdditionalCost { object });
        assert_eq!(game.observe(player).payment_request.unwrap().generic, 2);
        act(&mut game, Action::TapMana { card: first });
        reject(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 1, 0],
            },
        );
        act(&mut game, Action::TapMana { card: second });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(gear).attached_to,
            Some(game.object_ref(bearer))
        );
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

const PHYREXIAN_ACTIVATION: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Black),
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const DOUBLE_PHYREXIAN_ACTIVATION: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 2, 0, 0, 0],
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter {
                    kinds: 1 | 16,
                    other: true,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..PHYREXIAN_ACTIVATION.activated[0].cost
        },
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Black),
            Instruction::PhyrexianActivationCost(ChoiceColor::Black),
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
        ..PHYREXIAN_ACTIVATION.activated[0]
    }],
    ..PHYREXIAN_ACTIVATION
};

#[test]
fn two_phyrexian_activation_symbols_share_mana_life_and_object_costs() {
    let name = "Short Bow";
    let _rules = fixture_rules::activate(&[(named(name), &DOUBLE_PHYREXIAN_ACTIVATION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, name, Zone::Battlefield);
    let wrong = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 1];
    reject(&mut game, activate(source));
    let artifact = put(&mut game, player, "Clamorous Ironclad", Zone::Battlefield);
    let endpoints = [
        (ActivationCostRoute::Printed, 0, 2),
        (ActivationCostRoute::PhyrexianLife, 2, 1),
        (ActivationCostRoute::PhyrexianMultipleLife(4), 4, 0),
    ];
    let mut short = game.clone();
    short.state.players[player.index()].life = 3;
    act(&mut short, activate(source));
    assert!(!routes(&short, player).contains(&ActivationCostRoute::PhyrexianMultipleLife(4)));
    act(&mut game, activate(source));
    assert_eq!(routes(&game, player), endpoints.map(|row| row.0));
    assert!(routes(&game, player.other()).is_empty());
    let routes_on_wire: Vec<_> = game
        .observe(player)
        .cost_choices
        .iter()
        .map(|choice| serde_json::to_value(choice).unwrap()["activation_route"].clone())
        .collect();
    assert_eq!(
        routes_on_wire,
        [
            serde_json::json!("printed"),
            serde_json::json!("phyrexian_life"),
            serde_json::json!({"phyrexian_multiple_life": 4}),
        ]
    );
    for (route, life, black) in endpoints {
        let mut branch = game.clone();
        choose_route(&mut branch, player, route);
        let original = branch.object_ref(source);
        let opposing = branch.object_ref(wrong);
        reject(
            &mut branch,
            Action::ChooseAdditionalCost { object: original },
        );
        reject(
            &mut branch,
            Action::ChooseAdditionalCost { object: opposing },
        );
        let first = branch.object_ref(creature);
        let second = branch.object_ref(artifact);
        act(&mut branch, Action::ChooseAdditionalCost { object: first });
        reject(&mut branch, Action::ChooseAdditionalCost { object: first });
        act(&mut branch, Action::ChooseAdditionalCost { object: second });
        assert_eq!(branch.object_view(creature).zone, Zone::Battlefield);
        reject(&mut branch, Action::PayCosts { payment: [0; 6] });
        act(
            &mut branch,
            Action::PayCosts {
                payment: [0, 0, black, 0, 0, 1],
            },
        );
        assert!(branch.object_view(source).tapped);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(artifact).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[player.index()].life, 20 - life);
        settle(&mut branch);
        assert_eq!(branch.state.players[player.index()].life, 24 - life);
    }
}

#[test]
fn phyrexian_activation_cost_preserves_shared_costs_and_owned_routes() {
    let _rules = fixture_rules::activate(&[(named("Short Bow"), &PHYREXIAN_ACTIVATION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let seat = player.index();
        game.state.players[seat].life = 3;
        game.state.players[seat].mana = [0, 0, 1, 0, 0, 1];
        let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
        act(&mut game, activate(source));
        assert_eq!(
            routes(&game, player),
            [
                ActivationCostRoute::Printed,
                ActivationCostRoute::PhyrexianLife
            ]
        );
        assert!(routes(&game, player.other()).is_empty());

        let mut mana = game.clone();
        choose_route(&mut mana, player, ActivationCostRoute::Printed);
        act(
            &mut mana,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 1],
            },
        );
        assert_eq!(mana.state.players[seat].life, 3);
        assert_eq!(mana.state.players[seat].mana, [0; 6]);
        assert!(mana.object_view(source).tapped);

        choose_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
        assert_eq!(game.state.players[seat].life, 3);
        assert!(!game.object_view(source).tapped);
        reject(&mut game, Action::PayCosts { payment: [0; 6] });
        let life_payment = Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 1],
        };
        let snapshot = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == life_payment)
            .unwrap();
        let mut indexed = game.clone();
        act(&mut game, life_payment);
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[seat].life, 1);
        assert_eq!(game.state.players[seat].mana, [0, 0, 1, 0, 0, 0]);
        assert!(game.object_view(source).tapped);
        settle(&mut game);
        settle(&mut mana);
        assert_eq!(game.state.players[seat].life, 5);
        assert_eq!(mana.state.players[seat].life, 7);

        indexed.restore(&snapshot).unwrap();
        assert_eq!(indexed.state.players[seat].life, 3);
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
    }
}

const LIFE_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            life: 1,
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 1,
        ]))],
        sorcery: false,
        ..PHYREXIAN_ACTIVATION.activated[0]
    }],
    ..CardRules::EMPTY
};

#[test]
fn phyrexian_activation_cost_reserves_life_in_projected_mana_payments() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &PHYREXIAN_ACTIVATION),
        (named("Goldvein Pick"), &LIFE_MANA),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    game.state.players[actor.index()].mana = [0; 6];
    game.state.players[actor.index()].life = 2;
    let source = put(&mut game, actor, "Short Bow", Zone::Battlefield);
    let life_mana = put(&mut game, actor, "Goldvein Pick", Zone::Battlefield);
    // An otherwise legal nested mana activation cannot consume the life reserve.
    let mut funded = game.clone();
    funded.state.players[actor.index()].life = 3;
    act(&mut funded, activate(source));
    choose_route(&mut funded, actor, ActivationCostRoute::PhyrexianLife);
    let mana_activation = funded
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(
                action,
                Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. }
                    if *card == life_mana
            )
        })
        .unwrap();
    reject(&mut game, activate(source));
    let forest = put(&mut game, actor, "Forest", Zone::Battlefield);
    let mut too_little_life = game.clone();
    too_little_life.state.players[actor.index()].life = 1;
    reject(&mut too_little_life, activate(source));

    act(&mut game, activate(source));
    assert_eq!(routes(&game, actor), [ActivationCostRoute::PhyrexianLife]);
    choose_route(&mut game, actor, ActivationCostRoute::PhyrexianLife);
    reject(&mut game, mana_activation);
    act(&mut game, Action::TapMana { card: forest });
    pay(&mut game);
    assert_eq!(game.state.players[actor.index()].life, 0);
}
