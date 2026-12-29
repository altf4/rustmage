//! Amonkhet cast history, alternative prices, and activation rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TOOLS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCreatureActivationReduction(
            1,
        )],
    }],
    ..CardRules::EMPTY
};

const GRAVEYARD_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn graveyard_discount_pays_for_embalm_and_only_your_creature_activations() {
    let player = Player::P0;
    let tools = Card::from_name("Mind Stone").unwrap();
    let artifact = Card::from_name("Honed Khopesh").unwrap();
    let _rules = fixture_rules::activate(&[(tools, &TOOLS), (artifact, &GRAVEYARD_ARTIFACT)]);
    let mut game = scenario(player);
    let embalm = put(&mut game, player, "Aven Initiate", Zone::Graveyard);
    let returner = put(&mut game, player, "Reassembling Skeleton", Zone::Graveyard);
    let foreign = put(
        &mut game,
        player.other(),
        "Reassembling Skeleton",
        Zone::Graveyard,
    );
    let noncreature = spawn(&mut game, player, artifact, Zone::Graveyard);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 5];
    reject(&mut game, activation(embalm));

    let reducer = spawn(&mut game, player, tools, Zone::Battlefield);
    let mut missing_color = game.clone();
    missing_color.state.players[player.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut missing_color, activation(embalm));
    let mut departed = game.clone();
    departed.move_object(reducer, Zone::Exile);
    reject(&mut departed, activation(embalm));

    let mut return_game = game.clone();
    return_game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut return_game, activation(returner));
    pay(&mut return_game);
    assert_eq!(return_game.state.players[player.index()].mana, [0; 6]);
    settle(&mut return_game);
    assert!(return_game.object_view(returner).tapped);
    assert!(return_game.on_battlefield(returner));

    let mut artifact_game = game.clone();
    artifact_game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut artifact_game, activation(noncreature));
    artifact_game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut artifact_game, activation(noncreature));
    pay(&mut artifact_game);
    settle(&mut artifact_game);
    assert_eq!(artifact_game.state.players[player.index()].life, 21);

    let mut opposing_game = game.clone();
    act(&mut opposing_game, Action::Pass);
    opposing_game.state.players[player.other().index()].mana = [0, 0, 1, 0, 0, 0];
    reject(&mut opposing_game, activation(foreign));

    act(&mut game, activation(embalm));
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(embalm).zone, Zone::Exile);
    settle(&mut game);
    let copies: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(copies.len(), 1);
    let copy = game.object_view(copies[0]);
    assert_eq!(copy.name, "Aven Initiate");
    assert_eq!(copy.colors, 1);
    assert!(copy.has_subtype("Zombie") && copy.keywords.contains(Keywords::FLYING));
}

const APPROACH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfRepeatedApproachFromOwnHand { skip: 2 },
            Instruction::WinGame,
            Instruction::Skip(2),
            Instruction::PutSourceInLibrary {
                origin: Zone::Stack,
                position: LibraryPosition::FromTop(7),
            },
            Instruction::gain_life(7),
        ],
    ),
    extras: &rustmage_core::cards::authored::CardExtras {
        record_approach_cast: true,
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn a_countered_approach_still_enables_a_later_cast_from_hand() {
    let player = Player::P0;
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &APPROACH)]);
    let mut game = scenario(player);
    let first = spawn(&mut game, player, spell, Zone::Hand);
    let second = spawn(&mut game, player, spell, Zone::Hand);
    let counter = put(&mut game, player.other(), "Counterspell", Zone::Hand);
    cast(&mut game, first, None);

    let mut no_counter = game.clone();
    settle(&mut no_counter);
    assert_eq!(no_counter.outcome(), None);
    assert_eq!(no_counter.state.players[player.index()].life, 27);
    assert_eq!(no_counter.state.players[player.index()].library[2], first);

    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(first)));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}

const FORETOLD: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterLimitedZeroCast(
            CounterKind::Time,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn counter_limited_cast_price_uses_the_exact_provider_once_per_turn() {
    let player = Player::P0;
    let foretold = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(foretold, &FORETOLD)]);
    let mut game = scenario(player);
    let first = spawn(&mut game, player, foretold, Zone::Battlefield);
    let second = spawn(&mut game, player, foretold, Zone::Battlefield);
    let first_spell = put(&mut game, player, "Raise the Alarm", Zone::Hand);
    let second_spell = put(&mut game, player, "Raise the Alarm", Zone::Hand);
    let too_large = put(&mut game, player, "Divination", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    game.add_counter(first, CounterKind::Time, 2);
    game.add_counter(second, CounterKind::Time, 2);

    let zero = |game: &Game, card, provider| Action::AnnounceCounterLimitedZeroCast {
        object: game.object_ref(card),
        provider: game.object_ref(provider),
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let too_large_action = zero(&game, too_large, first);
    reject(&mut game, too_large_action);
    let first_action = zero(&game, first_spell, first);
    assert!(game.legal_actions().contains(&first_action));
    act(&mut game, first_action);
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    settle(&mut game);

    let reused = zero(&game, second_spell, first);
    reject(&mut game, reused);
    let alternate = zero(&game, second_spell, second);
    assert!(game.legal_actions().contains(&alternate));
    game.begin_turn();
    game.begin_step(Step::Main1);
    let fresh = zero(&game, second_spell, first);
    assert!(game.legal_actions().contains(&fresh));
}

const CYCLING_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CyclingZeroManaAtHandSize(7)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn cycling_zero_mana_route_keeps_the_exact_discard_at_seven_cards() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Glorious Anthem").unwrap(),
        &CYCLING_PROVIDER,
    )]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Glorious Anthem", Zone::Battlefield);
    let cycling = put(&mut game, player, "Desert Cerodon", Zone::Hand);
    for _ in 0..5 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    game.state.players[player.index()].mana = [0; 6];
    let announce = Action::AnnounceActivate {
        card: cycling,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(!game.legal_actions().contains(&announce));
    put(&mut game, player, "Forest", Zone::Hand);
    assert!(
        game.legal_actions().contains(&announce),
        "seven cards including the cycling card permit the zero mana alternative"
    );

    act(&mut game, announce);
    let view = game.observe(player);
    assert_eq!(view.cost_choices.len(), 1);
    let price = &view.cost_choices[0];
    assert_eq!(
        price.activation_route,
        Some(ActivationCostRoute::ZeroCycling)
    );
    assert_eq!(price.cost, ManaCost::ZERO);
    act(
        &mut game,
        Action::ChooseActivationCost { cost: price.index },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(player), 6);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 7);
}

#[test]
fn cycling_zero_mana_route_still_pays_imposed_activation_tax() {
    const TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (
            Card::from_name("Glorious Anthem").unwrap(),
            &CYCLING_PROVIDER,
        ),
        (Card::from_name("Solemnity").unwrap(), &TAX),
    ]);
    let player = Player::P1;
    let mut game = scenario(player.other());
    put(&mut game, player, "Glorious Anthem", Zone::Battlefield);
    put(&mut game, player.other(), "Solemnity", Zone::Battlefield);
    let cycling = put(&mut game, player, "Desert Cerodon", Zone::Hand);
    for _ in 0..6 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    let announce = Action::AnnounceActivate {
        card: cycling,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    game.state.players[player.index()].mana = [0; 6];
    assert!(!game.legal_actions().contains(&announce));

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, announce);
    let view = game.observe(player);
    assert_eq!(view.cost_choices.len(), 1);
    let price = &view.cost_choices[0];
    assert_eq!(
        price.activation_route,
        Some(ActivationCostRoute::ZeroCycling)
    );
    assert_eq!(price.cost.generic, 1);
    assert_eq!(price.cost.colored, [0; 6]);
    assert!(game.observe(player.other()).cost_choices.is_empty());
    act(
        &mut game,
        Action::ChooseActivationCost { cost: price.index },
    );
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    settle(&mut game);
}

#[test]
fn printed_cycling_price_remains_a_distinct_route_at_the_threshold() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Glorious Anthem").unwrap(),
        &CYCLING_PROVIDER,
    )]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Glorious Anthem", Zone::Battlefield);
    let cycling = put(&mut game, player, "Desert Cerodon", Zone::Hand);
    let next = put(&mut game, player, "Desert Cerodon", Zone::Hand);
    for _ in 0..5 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    let announce = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, announce(cycling));
    let choices = game.observe(player).cost_choices;
    assert_eq!(choices.len(), 2);
    let paid = choices
        .iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::Printed))
        .unwrap();
    let free = choices
        .iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::ZeroCycling))
        .unwrap();
    assert_eq!(paid.cost.colored, [0, 0, 0, 1, 0, 0]);
    let saved = game.snapshot();
    act(&mut game, Action::ChooseActivationCost { cost: paid.index });
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(!game.legal_actions().contains(&announce(next)));
    game.restore(&saved).unwrap();
    act(&mut game, Action::ChooseActivationCost { cost: free.index });
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 1, 0, 0]);
    act(&mut game, announce(next));
    assert_eq!(game.state.pending, Pending::PayCosts { player });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    assert_eq!(game.object_view(next).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(player).players[player.index()].cards_drawn_this_turn,
        2
    );
}
