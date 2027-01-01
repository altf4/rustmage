//! Triggered production and restricted spending through the regular funding solver.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const TWO_COLORLESS: Mana = [0, 0, 0, 0, 0, 2];
const MIXED: Mana = [0, 1, 0, 0, 0, 1];

const BONUS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledNonlandTapManaBonus],
    }],
    ..CardRules::EMPTY
};
const MIXED_TAP: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    program: &[Instruction::AddMana(ManaProduction::Tagged {
        production: &ManaProduction::Fixed(MIXED),
        quality: &ManaQuality {
            restriction: ManaRestriction::ArtifactSpell,
            spell_bonus: ManaSpellBonus::None,
            retention: ManaRetention::Step,
        },
    })],
};
const MIXED_PRODUCER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        MIXED_TAP,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            ..MIXED_TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(TWO_COLORLESS))],
            ..MIXED_TAP
        },
    ],
    ..CardRules::EMPTY
};

fn direct_mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn announce_mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::AnnounceMana {
        card,
        ability,
        counter_payment: Counters::default(),
        production,
    }
}

fn owned(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn sacrificed_nonland_bonus_is_independent_of_base_restrictions_and_funds_its_parent() {
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &BONUS),
        (Card::HillGiant, &MIXED_PRODUCER),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let provider = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let producer_ref = game.object_ref(producer);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    let mut missing = game.clone();
    missing.move_object(provider, Zone::Graveyard);
    reject(&mut missing, Action::AnnounceCast { card: spell });
    let mut unrestricted = game.clone();
    act(&mut unrestricted, direct_mana(producer, 0, MIXED));
    reject(&mut unrestricted, Action::ChooseMana { production: GREEN });
    act(
        &mut unrestricted,
        Action::ChooseMana {
            production: COLORLESS,
        },
    );
    assert_eq!(
        unrestricted.available_mana(p, mana_lots::Purpose::Other),
        COLORLESS
    );

    reject(&mut game, Action::AnnounceCast { card: spell });
    let mut without_tap = game.clone();
    act(&mut without_tap, direct_mana(producer, 1, MIXED));
    assert_eq!(
        without_tap.available_mana(p, mana_lots::Purpose::Other),
        [0; 6]
    );
    reject(&mut without_tap, Action::AnnounceCast { card: spell });
    act(&mut game, direct_mana(producer, 0, MIXED));
    assert_eq!(game.object_view(producer).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(p).mana_tap_bonus_source,
        Some(game.object_ref(provider))
    );
    reject(&mut unrestricted, Action::AnnounceCast { card: spell });
    owned(&mut game, Action::ChooseMana { production: BLUE });
    let lots = game.mana_lots(p);
    assert!(
        lots.iter()
            .any(|lot| lot.quality.producer == Some(producer_ref)
                && lot.quality.restriction == mana_lots::ManaRestrictionView::ArtifactSpell
                && lot.amounts == MIXED.map(u128::from))
    );
    assert!(lots.iter().any(
        |lot| lot.quality.producer == Some(game.object_ref(provider))
            && lot.quality.restriction == mana_lots::ManaRestrictionView::Unrestricted
            && lot.amounts == BLUE.map(u128::from)
    ));
    act(&mut game, Action::AnnounceCast { card: spell });
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, MIXED);
    assert_eq!(game.available_mana(p, mana_lots::Purpose::Other), [0; 6]);
}

#[test]
fn repeated_providers_count_once_per_nonland_tap_and_ignore_nontap_sources() {
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &BONUS),
        (Card::HillGiant, &MIXED_PRODUCER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    for _ in 0..2 {
        spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    }
    let creature = spawn(&mut game, p, Card::LlanowarElves, Zone::Battlefield);
    let land = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let mixed = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    act(&mut game, Action::TapMana { card: land });
    assert_eq!(game.state.players[p.index()].mana, GREEN);
    act(&mut game, Action::TapMana { card: creature });
    assert_eq!(game.state.players[p.index()].mana[4], 4);
    let mut nontap = game.clone();
    act(&mut nontap, direct_mana(mixed, 1, MIXED));
    assert_eq!(nontap.state.pending, Pending::Priority);
    assert_eq!(nontap.state.players[p.index()].mana, [0, 1, 0, 0, 4, 1]);
    act(&mut game, announce_mana(mixed, 2, TWO_COLORLESS));
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 4, 4]);
}

const EXILE_MANA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(COLORLESS),
            quality: &ManaQuality {
                restriction: ManaRestriction::ColoredSpellWithoutX,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..MIXED_TAP
    }],
    ..CardRules::EMPTY
};

fn exile_cost(game: &mut Game, source: CardId, fuel: CardId) {
    act(game, announce_mana(source, 0, COLORLESS));
    let object = game.object_ref(fuel);
    owned(game, Action::ChooseAdditionalCost { object });
    pay(game);
    assert_eq!(game.object_view(fuel).zone, Zone::Exile);
    assert!(!game.object_view(source).tapped);
    assert!(game.state.stack.is_empty());
}

#[test]
fn repeated_graveyard_exiles_provide_exact_colored_spell_funding_without_using_the_stack() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &EXILE_MANA), (Card::GoblinPiker, &BONUS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = BLUE;
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let foreign = spawn(&mut game, p.other(), Card::Forest, Zone::Graveyard);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    reject(&mut game, announce_mana(source, 0, COLORLESS));
    let first = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let second = spawn(&mut game, p, Card::Island, Zone::Graveyard);
    reject(&mut game, Action::AnnounceCast { card: spell });
    exile_cost(&mut game, source, first);
    assert_eq!(game.state.players[p.index()].mana, MIXED);
    let mut invalid = game.clone();
    act(&mut invalid, announce_mana(source, 0, COLORLESS));
    for id in [foreign, first] {
        let object = invalid.object_ref(id);
        reject(&mut invalid, Action::ChooseAdditionalCost { object });
    }
    exile_cost(&mut game, source, second);
    assert_eq!(game.state.players[p.index()].mana, [0, 1, 0, 0, 0, 2]);
    assert_eq!(game.available_mana(p, mana_lots::Purpose::Other), BLUE);
    act(&mut game, Action::AnnounceCast { card: spell });
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn a_colored_spell_only_lot_excludes_activations_colorless_spells_and_printed_x() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &EXILE_MANA)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    for _ in 0..2 {
        let fuel = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
        exile_cost(&mut game, source, fuel);
    }
    game.move_object(source, Zone::Exile);
    let artifact = put(&mut game, p, "Barkform Harvester", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: artifact });
    let ability = put(&mut game, p, "Spectral Sailor", Zone::Battlefield);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: ability,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let hydra = put(&mut game, p, "Wildwood Scourge", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: hydra });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 1
        }]
    );
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, TWO_COLORLESS);
}

const WUBRG: Mana = [1, 1, 1, 1, 1, 0];
const UG: Mana = [0, 1, 0, 0, 1, 0];
const GG: Mana = [0, 0, 0, 0, 2, 0];
const PRODUCER: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(WUBRG),
            quality: &ManaQuality {
                restriction: ManaRestriction::Nongeneric,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..MIXED_TAP
    }],
    ..CardRules::EMPTY
};

fn cast_payment(card: CardId, payment: Mana) -> Action {
    Action::Cast {
        card,
        target: None,
        payment,
    }
}

#[test]
fn direct_evoke_checks_which_costs_the_mana_can_actually_pay() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PRODUCER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    for _ in 0..2 {
        put(&mut game, p, "Krosan Drover", Zone::Battlefield);
        let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        act(&mut game, direct_mana(producer, 0, WUBRG));
    }
    let card = put(&mut game, p, "Aethersnipe", Zone::Hand);
    // Normal costs {1}{U} and evoke costs {U}{U}. Only the latter can
    // spend both units of blue mana restricted to nongeneric symbols.
    let action = cast_payment(card, [0, 2, 0, 0, 0, 0]);
    let mut direct = game.clone();
    owned(&mut direct, action.clone());
    assert!(direct.state.stack.last().unwrap().cast.unwrap().evoked);

    // One unrestricted blue makes the same payment ambiguous.
    game.state.players[p.index()].mana[1] += 1;
    reject(&mut game, action);
    act(&mut game, Action::AnnounceCast { card });
    assert_eq!(game.observe(p).cost_choices.len(), 2);
}

#[test]
fn direct_evoke_shares_one_mana_inventory_across_payment_splits() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PRODUCER)]);
    let p = Player::P0;
    for n in [4, 16] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [6; 6];
        for _ in 0..n {
            let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
            act(&mut game, direct_mana(producer, 0, WUBRG));
        }
        let card = put(&mut game, p, "Aethersnipe", Zone::Hand);
        assert_eq!(game.mana_lots(p).len(), n);
        Game::take_mana_pool_reads();
        let actions = game.legal_actions();
        let reads = Game::take_mana_pool_reads();
        // Five generic mana across six colors, plus one generic for evoke.
        assert_eq!(
            actions
                .iter()
                .filter(|a| matches!(a, Action::Cast { card: id, .. } if *id == card))
                .count(),
            252 + 6
        );
        assert!(reads <= 16 * n, "{reads} reads for {n} lots");
    }
}

#[test]
fn five_color_tap_cannot_pay_generic_even_after_departure_or_with_another_restricted_copy() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PRODUCER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let artifact = put(&mut game, p, "Barkform Harvester", Zone::Hand);
    let elf = spawn(&mut game, p, Card::LlanowarElves, Zone::Hand);
    let hydra = put(&mut game, p, "Wildwood Scourge", Zone::Hand);
    for card in [bear, artifact] {
        reject(&mut game, Action::AnnounceCast { card });
    }
    let mut guided = game.clone();
    act(&mut guided, Action::AnnounceCast { card: elf });
    owned(&mut guided, direct_mana(producer, 0, WUBRG));
    pay(&mut guided);
    assert_eq!(guided.state.players[p.index()].mana, [1, 1, 1, 1, 0, 0]);
    let mut x = game.clone();
    act(&mut x, Action::AnnounceCast { card: hydra });
    reject(&mut x, Action::ChooseX { value: 1 });
    owned(&mut game, direct_mana(producer, 0, WUBRG));
    game.move_object(producer, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, WUBRG);
    assert_eq!(
        game.observe(p).mana_lots[0].restriction,
        ManaRestrictionView::Nongeneric
    );
    reject(&mut game, cast_payment(bear, UG));
    reject(&mut game, Action::AnnounceCast { card: bear });
    let second = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    act(&mut game, announce_mana(second, 0, WUBRG));
    pay(&mut game);
    reject(&mut game, cast_payment(bear, GG));
    reject(&mut game, Action::AnnounceCast { card: bear });
    game.state.players[p.index()].mana[4] += 1;
    let mut direct = game.clone();
    reject(&mut direct, cast_payment(bear, UG));
    owned(&mut direct, cast_payment(bear, GG));
    assert_eq!(direct.state.players[p.index()].mana, [2, 2, 2, 2, 1, 0]);
    act(&mut game, Action::AnnounceCast { card: bear });
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.available, GG);
    assert!(domain.contains(GG) && !domain.contains(UG));
    reject(&mut game, Action::PayCosts { payment: UG });
    owned(&mut game, Action::PayCosts { payment: GG });
    assert_eq!(game.state.players[p.index()].mana, [2, 2, 2, 2, 1, 0]);
    for branch in [&mut game, &mut direct] {
        let restricted_green = branch
            .mana_lots(p)
            .iter()
            .map(|lot| lot.amounts[4])
            .sum::<u128>();
        assert_eq!(restricted_green, 1);
        settle(branch);
        assert!(branch.on_battlefield(bear));
    }
}

#[test]
fn debiting_the_same_color_can_preserve_either_the_restricted_or_the_ordinary_unit() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PRODUCER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = GREEN;
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    act(&mut game, direct_mana(producer, 0, WUBRG));
    let elf = spawn(&mut game, p, Card::LlanowarElves, Zone::Hand);
    owned(&mut game, cast_payment(elf, GREEN));
    let range = game.mana_lot_spend_range().unwrap();
    assert_eq!((range.color, range.minimum, range.maximum), (4, 0, 1));
    reject(&mut game, Action::ChooseManaLotSpend { amount: 2 });
    for amount in [0, 1] {
        let mut branch = game.clone();
        owned(&mut branch, Action::ChooseManaLotSpend { amount });
        assert_eq!(branch.state.players[p.index()].mana, WUBRG);
        assert_eq!(branch.mana_lots(p)[0].amounts[4], u128::from(1 - amount));
    }
}

const CONVERTER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                mana_component: true,
                colored: BLUE,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
            ..MIXED_TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                mana_component: true,
                generic: 1,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
            ..MIXED_TAP
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn only_the_colored_converter_cost_can_fund_a_generic_shortfall_in_the_parent() {
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &PRODUCER),
        (Card::GoblinPiker, &CONVERTER),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let converter = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let convert = |ability| Action::ActivateMana {
        card: converter,
        ability,
        counter_payment: Counters::default(),
        production: COLORLESS,
        payment: BLUE,
    };
    let mut direct = game.clone();
    act(&mut direct, direct_mana(producer, 0, WUBRG));
    reject(&mut direct, convert(1));
    reject(&mut direct, announce_mana(converter, 1, COLORLESS));
    act(&mut direct, convert(0));
    assert_eq!(direct.state.players[p.index()].mana, [1, 0, 1, 1, 1, 1]);
    reject(&mut game, Action::AnnounceCast { card: bear });
    act(&mut game, direct_mana(producer, 0, WUBRG));
    reject(&mut game, convert(1));
    owned(&mut game, convert(0));
    act(&mut game, Action::AnnounceCast { card: bear });
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [1, 0, 1, 1, 0, 0]);
    settle(&mut game);
    assert!(game.on_battlefield(bear));
}

const FLEXIBLE: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpendManaAsAnyColor],
    }],
    ..CardRules::EMPTY
};
#[test]
fn a_spend_as_any_permission_changes_the_color_match_and_preserves_the_generic_limit() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &PRODUCER), (Card::GoblinPiker, &FLEXIBLE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    act(&mut game, direct_mana(producer, 0, WUBRG));
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.players[p.index()].mana[5] = 2;
    let bad = [1, 1, 0, 0, 0, 1];
    let good = [0, 0, 0, 1, 0, 2];
    let mut direct = game.clone();
    reject(&mut direct, cast_payment(spell, bad));
    owned(&mut direct, cast_payment(spell, good));
    act(&mut game, Action::AnnounceCast { card: spell });
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.nongeneric.unwrap().symbols, BLUE);
    assert!(!domain.contains(bad) && domain.contains(good));
    assert_eq!(
        game.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::PayCosts { .. }))
            .count(),
        5
    );
    reject(&mut game, Action::PayCosts { payment: bad });
    owned(&mut game, Action::PayCosts { payment: good });
    for branch in [&mut direct, &mut game] {
        assert_eq!(branch.state.players[p.index()].mana, [1, 1, 1, 0, 1, 0]);
        settle(branch);
        assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, 2);
    }
}

#[test]
fn a_snow_producer_can_pay_snow_symbols_but_cannot_pay_generic_mana() {
    use rustmage_core::cards::authored::CardExtras;
    const SNOW_PRODUCER: CardRules = CardRules {
        extras: &CardExtras {
            snow: true,
            ..CardExtras::EMPTY
        },
        ..PRODUCER
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SNOW_PRODUCER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let troll = put(&mut game, p, "Icehide Troll", Zone::Battlefield);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    act(&mut game, direct_mana(producer, 0, WUBRG));
    reject(&mut game, Action::AnnounceCast { card: bear });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: troll,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let domain = game.mana_payment_domain().unwrap();
    assert!(domain.contains(UG));
    assert_eq!(domain.snow.unwrap().required, 2);
    owned(&mut game, Action::PayCosts { payment: UG });
    settle(&mut game);
    assert!(game.object_view(troll).tapped);
    assert_eq!(game.state.players[p.index()].mana, [1, 0, 1, 1, 0, 0]);
}

#[test]
fn flexible_symbol_intervals_are_bounded_even_above_a_single_mana_counter() {
    // Only the last component can pay the u32::MAX generic part. The two
    // remaining symbols can each be paid with any of five restricted colors.
    let mut restricted = [u32::MAX; 6];
    restricted[5] = 0;
    let domain = ManaPaymentDomain {
        available: [u32::MAX; 6],
        required: [0; 6],
        generic: u32::MAX,
        additional_generic: 2,
        snow: None,
        snow_as_any_color: None,
        nongeneric: Some(NongenericPaymentConstraint {
            symbols: GG,
            restricted,
            restricted_snow: [0; 6],
        }),
    };
    let mut options = Vec::new();
    domain.representatives(|payment| options.push(payment));
    assert_eq!(options.len(), 15);
    assert!(
        options
            .iter()
            .all(|&payment| payment[5] == u32::MAX && domain.contains(payment))
    );
    assert!(!domain.contains([1, 1, 1, 0, 0, u32::MAX - 1]));
    assert!(domain.contains([1, 0, 0, 1, 0, u32::MAX]));
}

#[test]
fn a_nonland_bonus_can_pay_generic_from_a_restricted_five_color_activation() {
    let _scope =
        fixture_rules::activate(&[(Card::GoblinPiker, &BONUS), (Card::HillGiant, &PRODUCER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let provider = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, direct_mana(producer, 0, WUBRG));
    assert_eq!(
        game.observe(p).mana_tap_bonus_source,
        Some(game.object_ref(provider))
    );
    reject(
        &mut game,
        Action::ChooseMana {
            production: COLORLESS,
        },
    );
    for (production, payment) in [(BLUE, UG), (GREEN, GG)] {
        let mut branch = game.clone();
        owned(&mut branch, Action::ChooseMana { production });
        act(&mut branch, Action::AnnounceCast { card: spell });
        reject(
            &mut branch,
            Action::PayCosts {
                payment: [1, 0, 0, 0, 1, 0],
            },
        );
        owned(&mut branch, Action::PayCosts { payment });
        assert_eq!(branch.state.players[p.index()].mana, [1, 1, 1, 1, 0, 0]);
        assert!(
            branch
                .mana_lots(p)
                .iter()
                .all(|lot| lot.quality.restriction == ManaRestrictionView::Nongeneric)
        );
    }
}
