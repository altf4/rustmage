//! Shared battlefield permission to cast matching cards from one's graveyard.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PAID_ORIGIN: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CastFromGraveyardWithLife {
        filter: CastFilter::Artifact,
        life: 3,
        entry_counter: CounterKind::Finality,
    }],
}];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: PAID_ORIGIN,
    extras: &CardExtras {
        static_ability_groups: PAID_ORIGIN,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn route(g: &Game, card: CardId) -> Action {
    Action::AnnounceGraveyardWithLife {
        object: g.object_ref(card),
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
        life: 3,
        entry_counter: Some(CounterKind::Finality),
    }
}

fn choose_cost(g: &mut Game, kind: CastCostClause) {
    let clause = g
        .observe(g.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == kind && !row.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

#[test]
fn paid_origin_checks_timing_ownership_and_joint_life_and_mana_funding() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Clamorous Ironclad", Zone::Graveyard);
    let other_artifact = put(&mut g, p.other(), "Clamorous Ironclad", Zone::Graveyard);
    let nonartifact = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let hidden = put(&mut g, p, "Clamorous Ironclad", Zone::Hand);
    let action = route(&g, artifact);
    reject(&mut g, action.clone());

    g.state.objects[provider as usize].controller = p;
    for id in [other_artifact, nonartifact, hidden] {
        let forbidden = route(&g, id);
        reject(&mut g, forbidden);
    }
    let view = g.observe(p.other());
    assert!(
        view.objects
            .iter()
            .any(|o| o.id == artifact && o.zone == Zone::Graveyard)
    );
    assert!(!view.objects.iter().any(|o| o.id == hidden));
    assert!(!view.actions.contains(&action));

    g.state.step = Step::BeginCombat;
    reject(&mut g, action.clone());
    g.state.step = Step::Main1;
    g.state.players[p.index()].life = 2;
    reject(&mut g, action.clone());
    g.state.players[p.index()].life = 3;
    assert!(g.legal_actions().contains(&action));
    g.state.players[p.index()].life = 4;
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, action.clone());

    for _ in 0..3 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    put(&mut g, p, "Mountain", Zone::Battlefield);
    act(&mut g, action);
    for _ in 0..4 {
        choose(&mut g, |a| matches!(a, Action::TapMana { .. }));
    }
    act(&mut g, Action::BeginOrderedCosts);
    choose_cost(&mut g, CastCostClause::Life(3));
    assert_eq!(g.state.players[p.index()].life, 1);
    choose_cost(&mut g, CastCostClause::Mana);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(g.counter_amounts(artifact).get(CounterKind::Finality), 1);
    g.move_object(artifact, Zone::Graveyard);
    assert_eq!(g.object_view(artifact).zone, Zone::Exile);
}

#[test]
fn paid_origin_receipt_survives_provider_departure_and_owned_branch_restore() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Interface Ace", Zone::Graveyard);
    let normal = Action::AnnounceCast { card: artifact };
    g.grant_graveyard_permission(p, g.object_ref(artifact), GraveyardCastKind::Cast);

    let action = route(&g, artifact);
    let origin = g.snapshot();
    let revision = g.revision();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut raw = g.clone();
    let mut indexed = g.clone();
    act(&mut raw, action.clone());
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    for branch in [&mut raw, &mut indexed] {
        pay(branch);
        choose_cost(branch, CastCostClause::Life(3));
        branch.move_object(provider, Zone::Graveyard);
        settle(branch);
        assert_eq!(
            branch.counter_amounts(artifact).get(CounterKind::Finality),
            1
        );
        assert_eq!(branch.state.players[p.index()].life, 17);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&origin).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );

    act(&mut indexed, normal);
    pay(&mut indexed);
    settle(&mut indexed);
    assert_eq!(
        indexed.counter_amounts(artifact).get(CounterKind::Finality),
        0
    );
    assert_eq!(indexed.state.players[p.index()].life, 20);

    g.move_object(artifact, Zone::Exile);
    g.move_object(artifact, Zone::Graveyard);
    reject(&mut g, action);
    assert!(g.legal_actions().contains(&route(&g, artifact)));
}

#[test]
fn countered_paid_artifact_never_gives_a_later_cast_finality() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Clamorous Ironclad", Zone::Graveyard);
    let negate = put(&mut g, p.other(), "Negate", Zone::Hand);
    let paid = route(&g, artifact);
    act(&mut g, paid);
    pay(&mut g);
    choose_cost(&mut g, CastCostClause::Life(3));
    act(&mut g, Action::Pass);
    cast(&mut g, negate, Some(Target::Spell(artifact)));
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life, 17);

    g.move_object(provider, Zone::Graveyard);
    g.grant_graveyard_permission(p, g.object_ref(artifact), GraveyardCastKind::Cast);
    cast(&mut g, artifact, None);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(g.counter_amounts(artifact).get(CounterKind::Finality), 0);
    assert_eq!(g.state.players[p.index()].life, 17);
}

const PHYREXIAN_PAYMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        phyrexian_spell_symbol: Some(ChoiceColor::Black),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn printed_phyrexian_spell_pays_exactly_one_symbol_with_life_or_mana() {
    let card = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PHYREXIAN_PAYMENT)]);
    let mana_route = Action::ChooseSpellCost { cost: 0 };
    let life_route = Action::ChooseSpellCost { cost: 1 };
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Phyrexian Arena", Zone::Hand);
        let announce = Action::AnnounceCast { card: spell };
        let full_mana = [0, 0, 2, 0, 0, 1];
        let one_black = [0, 0, 1, 0, 0, 1];

        let mut short = game.clone();
        short.state.players[player.index()].mana = one_black;
        short.state.players[player.index()].life = 1;
        reject(&mut short, announce.clone());
        short.state.players[player.index()].life = 5;
        short.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut short, announce.clone());
        short.state.players[player.index()].mana = one_black;
        act(&mut short, announce.clone());
        reject(&mut short, mana_route.clone());
        assert!(short.legal_actions().contains(&life_route));

        game.state.players[player.index()].mana = full_mana;
        game.state.players[player.index()].life = 5;
        act(&mut game, announce);
        assert_eq!(game.state.pending, Pending::SpellCost { player });
        let choices = game.observe(player).cost_choices;
        assert_eq!(choices[0].cost.colored, [0, 0, 2, 0, 0, 0]);
        assert_eq!(choices[0].phyrexian_life, None);
        assert_eq!(choices[1].cost.colored, [0, 0, 1, 0, 0, 0]);
        assert_eq!(choices[1].phyrexian_life, Some(2));
        assert_eq!(choices[0].cost.generic, 1);
        assert_eq!(choices[1].cost.generic, 1);
        assert!(game.observe(player.other()).cost_choices.is_empty());
        reject(&mut game, Action::ChooseSpellCost { cost: 2 });

        let before_choice = game.snapshot();
        let mut mana = game.clone();
        act(&mut mana, mana_route.clone());
        act(&mut mana, Action::PayCosts { payment: full_mana });
        assert_eq!(mana.state.players[player.index()].life, 5);
        assert_eq!(mana.state.stack.last().unwrap().mana_value(), 3);

        let mut indexed = game.clone();
        let slot = game
            .legal_actions()
            .iter()
            .position(|action| *action == life_route)
            .unwrap();
        indexed.apply_index(player, game.revision(), slot).unwrap();
        act(&mut game, life_route.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[player.index()].life, 5);
        act(&mut game, Action::BeginOrderedCosts);
        choose_cost(&mut game, CastCostClause::Life(2));
        assert_eq!(game.state.players[player.index()].life, 3);
        choose_cost(&mut game, CastCostClause::Mana);
        act(&mut game, Action::PayCosts { payment: one_black });
        assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 1, 0, 0, 0]);
        settle(&mut game);
        assert!(game.on_battlefield(spell));

        indexed.restore(&before_choice).unwrap();
        assert_eq!(indexed.state.players[player.index()].life, 5);
        assert!(indexed.legal_actions().contains(&life_route));
        assert!(indexed.legal_actions().contains(&mana_route));
    }
}

#[test]
fn phyrexian_spell_cost_still_applies_when_played_normally_from_exile() {
    let card = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PHYREXIAN_PAYMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Phyrexian Arena", Zone::Exile);
    let action = Action::AnnounceExile { card: spell };
    reject(&mut game, action.clone());
    game.grant_exile_play_permission(player, game.object_ref(spell), false);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 1];
    game.state.players[player.index()].life = 4;
    act(&mut game, action);
    reject(&mut game, Action::ChooseSpellCost { cost: 0 });
    act(&mut game, Action::ChooseSpellCost { cost: 1 });
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost(&mut game, CastCostClause::Mana);
    pay(&mut game);
    choose_cost(&mut game, CastCostClause::Life(2));
    settle(&mut game);
    assert!(game.on_battlefield(spell));
    assert_eq!(game.state.players[player.index()].life, 2);
}

const COMPLEATED_PAYMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        phyrexian_spell_symbols: &[
            PhyrexianSymbol::Mono(ChoiceColor::Black),
            PhyrexianSymbol::Hybrid {
                primary: ChoiceColor::Black,
                secondary: ChoiceColor::Blue,
            },
        ],
        replacement_effects: &[ReplacementSpec::Compleated],
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn phyrexian_spell_splits_and_compleated_preserve_exact_owned_payment() {
    let name = "Liliana, Dreadhorde General";
    let card = Card::from_name(name).unwrap();
    let _rules = fixture_rules::activate(&[(card, &COMPLEATED_PAYMENT)]);
    let player = Player::P1;
    let doubling = "Doubling Season";
    let mut game = scenario(player);
    let spell = put(&mut game, player, name, Zone::Hand);
    let doubler = put(&mut game, player, doubling, Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 1, 2, 0, 0, 4];
    let announce = Action::AnnounceCast { card: spell };
    act(&mut game, announce);
    assert!(game.observe(player.other()).cost_choices.is_empty());
    let options = game.observe(player).cost_choices;
    let expectations = [(0, 2, 0), (0, 1, 2), (1, 1, 0), (0, 0, 4), (1, 0, 2)];
    assert_eq!(options.len(), expectations.len());
    for (blue, black, life) in expectations {
        let option = options
            .iter()
            .find(|option| {
                option.cost.colored == [0, blue, black, 0, 0, 0]
                    && option.phyrexian_life.unwrap_or(0) == life
            })
            .unwrap();
        assert_eq!(option.cost.generic, 4);
        let choice = Action::ChooseSpellCost { cost: option.index };
        let mut branch = game.clone();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        act(&mut branch, choice);
        indexed.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(branch.snapshot(), indexed.snapshot());
        if life != 0 {
            act(&mut branch, Action::BeginOrderedCosts);
            choose_cost(&mut branch, CastCostClause::Life(life));
            choose_cost(&mut branch, CastCostClause::Mana);
        }
        act(
            &mut branch,
            Action::PayCosts {
                payment: [0, blue, black, 0, 0, 4],
            },
        );
        assert_eq!(
            branch.state.players[player.index()].life,
            20 - i128::from(life)
        );
        assert_eq!(branch.state.stack.last().unwrap().mana_value(), 6);
        let life = u64::from(life);
        if life != 0 {
            act(&mut branch, Action::Pass);
            act(&mut branch, Action::Pass);
            let mut doubled_first = branch.clone();
            let doubler = branch.object_ref(doubler);
            let source = branch.object_ref(spell);
            act(
                &mut doubled_first,
                Action::ChooseReplacement {
                    source: doubler,
                    ability: 1,
                },
            );
            settle(&mut doubled_first);
            assert_eq!(
                doubled_first
                    .counter_amounts(spell)
                    .get(CounterKind::Loyalty),
                12 - life
            );
            act(
                &mut branch,
                Action::ChooseReplacement { source, ability: 0 },
            );
        }
        settle(&mut branch);
        assert_eq!(
            branch.counter_amounts(spell).get(CounterKind::Loyalty),
            2 * (6 - life)
        );
        if life != 0 {
            branch.move_object(spell, Zone::Exile);
            let movement = branch.entry_move(spell, Zone::Battlefield, false);
            branch.stage_entries(vec![movement], None);
            assert!(!branch.advance_entries());
            assert_eq!(branch.counter_amounts(spell).get(CounterKind::Loyalty), 12);
        }
        indexed.restore(&game.snapshot()).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn compleated_ignores_other_life_fees_and_uncast_entries() {
    let name = "Liliana, Dreadhorde General";
    let card = Card::from_name(name).unwrap();
    let provider = Card::GrizzlyBears;
    const PAID_WALKER: &[StaticAbilityGroup] = &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastFromGraveyardWithLife {
            filter: CastFilter::Planeswalker,
            life: 3,
            entry_counter: CounterKind::Finality,
        }],
    }];
    const WALKER_PROVIDER: CardRules = CardRules {
        static_groups: PAID_WALKER,
        extras: &CardExtras {
            static_ability_groups: PAID_WALKER,
            ..CardExtras::EMPTY
        },
        ..PROVIDER
    };
    let _rules =
        fixture_rules::activate(&[(card, &COMPLEATED_PAYMENT), (provider, &WALKER_PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, name, Zone::Graveyard);
    let ordinary_entry = put(&mut game, player, name, Zone::Exile);
    let movement = game.entry_move(ordinary_entry, Zone::Battlefield, false);
    game.stage_entries(vec![movement], None);
    assert!(!game.advance_entries());
    assert_eq!(
        game.counter_amounts(ordinary_entry)
            .get(CounterKind::Loyalty),
        6
    );
    // Move the already-verified uncast entry away before the cast to avoid the legend rule.
    game.move_object(ordinary_entry, Zone::Exile);
    game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 4];
    game.state.players[player.index()].life = 4;
    let announcement = route(&game, spell);
    act(&mut game, announcement);
    let choices = game.observe(player).cost_choices;
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].phyrexian_life, None);
    let cost = choices[0].index;
    let next = Action::ChooseSpellCost { cost };
    if game.legal_actions().contains(&next) {
        act(&mut game, next);
    }
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost(&mut game, CastCostClause::Life(3));
    choose_cost(&mut game, CastCostClause::Mana);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 1);
    assert_eq!(game.counter_amounts(spell).get(CounterKind::Finality), 1);
    assert_eq!(game.counter_amounts(spell).get(CounterKind::Loyalty), 6);
}

const COUNTED_DISCARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 2, 0, 0],
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardCards(std::num::NonZeroU16::new(2).unwrap()),
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Red),
            Instruction::PhyrexianActivationCost(ChoiceColor::Red),
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Indestructible,
                amount: 1,
            },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_counted_discard_activation_owns_private_choices_and_pays_once() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COUNTED_DISCARD)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let first = put(&mut game, player, "Mountain", Zone::Hand);
        let foreign = put(&mut game, other, "Shock", Zone::Hand);
        let buried = put(&mut game, player, "Island", Zone::Graveyard);
        let payment = [0, 0, 0, 0, 0, 1];
        game.state.players[player.index()].mana = payment;
        let announce = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, announce.clone());
        let second = put(&mut game, player, "Shock", Zone::Hand);
        let retained = put(&mut game, player, "Forest", Zone::Hand);
        let expected_kinds = game.object_view(first).kinds | game.object_view(second).kinds;
        let destination = if player == Player::P1 {
            put(&mut game, other, "Rest in Peace", Zone::Battlefield);
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        act(&mut game, announce);
        if matches!(game.state.pending, Pending::ActivationCost { .. }) {
            let cost = game
                .observe(player)
                .cost_choices
                .into_iter()
                .find(|choice| {
                    choice.activation_route == Some(ActivationCostRoute::PhyrexianMultipleLife(4))
                })
                .unwrap()
                .index;
            act(&mut game, Action::ChooseActivationCost { cost });
        }
        assert_eq!(game.state.pending, Pending::AdditionalCost { player });
        let selection = |g: &Game, card| Action::ChooseAdditionalCost {
            object: g.object_ref(card),
        };
        for card in [foreign, buried, source] {
            let action = selection(&game, card);
            reject(&mut game, action);
        }
        let first_choice = selection(&game, first);
        act(&mut game, first_choice.clone());
        reject(&mut game, first_choice);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(
            game.observe(player).additional_cost.unwrap().selected_group,
            [game.object_ref(first)]
        );
        assert!(game.observe(other).additional_cost.is_none());
        assert!(game.observe(other).actions.is_empty());

        let saved = game.snapshot();
        let second_choice = selection(&game, second);
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == second_choice)
            .unwrap();
        let mut restored = game.clone();
        restored.restore(&saved).unwrap();
        assert_eq!(
            restored.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        restored
            .apply_index(player, restored.revision(), index)
            .unwrap();
        act(&mut game, second_choice);
        assert_eq!(game.snapshot(), restored.snapshot());
        assert_eq!(game.object_view(second).zone, Zone::Hand);
        reject(&mut game, Action::PayCosts { payment: [0; 6] });
        act(&mut game, Action::PayCosts { payment });
        assert_eq!(game.object_view(first).zone, destination);
        assert_eq!(game.object_view(second).zone, destination);
        let paid = game
            .state
            .stack
            .last()
            .unwrap()
            .paid_additional_cost
            .as_ref()
            .unwrap();
        assert_eq!(paid.selected, 2);
        assert_eq!(paid.count, 2);
        assert_eq!(paid.discarded_kinds, Some(expected_kinds));
        assert_eq!(game.object_view(retained).zone, Zone::Hand);
        assert_eq!(game.object_view(foreign).zone, Zone::Hand);
        assert_eq!(
            game.state.players[player.index()].cards_discarded_this_turn,
            2
        );
        assert_eq!(game.state.players[player.index()].life, 16);
        assert_eq!(game.counter_count(source, CounterKind::Indestructible), 0);
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Indestructible), 1);
    }
}
