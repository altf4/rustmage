use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SNOW_FOREST: CardRules = CardRules {
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RETAINED_SNOW_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(4),
            Instruction::AddRetainedManaScaled {
                color: 5,
                amount: AmountValue::SnowManaSpent,
                retention: ManaRetention::Turn,
            },
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn a_resolving_snow_spell_retains_colorless_snow_mana_only_for_funded_snow_units() {
    let spell = Card::from_name("Lightning Strike").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Mountain, &SNOW_FOREST),
        (spell, &RETAINED_SNOW_SPELL),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let target = put(&mut game, actor.other(), "Grizzly Bears", Zone::Battlefield);
    let mountain = put(&mut game, actor, "Mountain", Zone::Battlefield);
    let card = put(&mut game, actor, spell.name(), Zone::Hand);
    game.state.players[actor.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, card, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.observe(actor).mana_lots.len(), 1);
    let lot = &game.observe(actor).mana_lots[0];
    assert!(lot.snow_source);
    assert_eq!(lot.retention, ManaRetention::Turn);
    assert_eq!(lot.amounts, [0, 0, 0, 0, 0, 1]);
    game.begin_step(Step::End);
    assert_eq!(game.observe(actor).mana_lots.len(), 1);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(actor).mana_lots.is_empty());
}

const SNOW_LAND_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(rustmage_core::cards::authored::object(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedSnow],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachmentManaBonus(
                ManaProduction::any_color(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn snow_aura_and_enchanted_land_produce_distinct_snow_lots_for_the_lands_controller() {
    let aura = Card::from_name("Blighted Burgeoning").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &SNOW_LAND_AURA)]);
    let actor = Player::P0;
    let opponent = actor.other();
    let mut game = scenario(actor);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let enchantment = put(&mut game, actor, aura.name(), Zone::Hand);
    assert!(!game.object_view(land).snow);
    cast(&mut game, enchantment, Some(Target::Card(land)));
    settle(&mut game);
    assert!(game.object_view(land).snow);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    game.state.players[opponent.index()].mana = [0; 6];
    let blue = [0, 1, 0, 0, 0, 0];
    act(&mut game, Action::TapMana { card: land });
    reject(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    act(&mut game, Action::ChooseMana { production: blue });
    let observer = game.observe(opponent);
    assert!(
        observer
            .mana_lots
            .iter()
            .all(|lot| lot.snow_source && lot.player == opponent)
    );
    let produced = game.mana_lots(opponent);
    assert_eq!(produced.len(), 2);
    assert!(
        produced
            .iter()
            .any(|lot| lot.quality.producer == Some(game.object_ref(land)))
    );
    assert!(produced.iter().any(
        |lot| lot.quality.producer == Some(game.object_ref(enchantment))
            && lot.amounts == blue.map(u128::from)
    ));
    game.move_object(enchantment, Zone::Graveyard);
    assert!(!game.object_view(land).snow);
    assert!(
        game.observe(opponent)
            .mana_lots
            .iter()
            .all(|lot| lot.snow_source)
    );
}

const SNOW_AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::ControlledSnow(2),
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const SNOW_BOUNCER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        snow: true,
        cost_reductions: &[SNOW_AFFINITY],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, SNOW_AFFINITY)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::PreventKindsUntapInTargetPlayersNextStep(
            1 | 16,
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnSnowLands(3),
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 2,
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
        program: &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn snow_land_return_cost_is_exact_owned_and_follows_live_land_types() {
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &SNOW_FOREST),
        (Card::HillGiant, &SNOW_BOUNCER),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let first = put(&mut game, actor, "Forest", Zone::Battlefield);
    let second = put(&mut game, actor, "Forest", Zone::Battlefield);
    let borrowed = put(&mut game, actor.other(), "Forest", Zone::Battlefield);
    let enemy = put(&mut game, actor.other(), "Forest", Zone::Battlefield);
    let plain = put(&mut game, actor, "Mountain", Zone::Battlefield);
    let giant = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    let activate = Action::AnnounceActivate {
        card: giant,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    game.record_control(game.object_ref(borrowed), actor, None);
    let select = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    act(&mut game, activate);
    for invalid in [enemy, plain, giant] {
        let action = select(&game, invalid);
        reject(&mut game, action);
    }
    for land in [first, second] {
        let choice = select(&game, land);
        act(&mut game, choice.clone());
        reject(&mut game, choice);
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    }
    let third = select(&game, borrowed);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == third)
        .unwrap();
    let revision = game.revision();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(&mut game, third.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, third);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    for land in [first, second, borrowed] {
        assert_eq!(game.object_view(land).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(borrowed).owner, actor.other());
    settle(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Hand);
}

#[test]
fn snow_affinity_reduces_generic_and_the_next_untap_uses_live_types_and_control() {
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &SNOW_FOREST),
        (Card::HillGiant, &SNOW_BOUNCER),
    ]);
    let actor = Player::P0;
    let opponent = actor.other();
    let mut game = scenario(actor);
    let giant = put(&mut game, actor, "Hill Giant", Zone::Hand);
    game.state.players[actor.index()].mana = [0, 0, 0, 1, 0, 0];
    let announce = Action::AnnounceCast { card: giant };
    reject(&mut game, announce.clone());
    for _ in 0..3 {
        put(&mut game, actor, "Forest", Zone::Battlefield);
    }
    act(&mut game, announce);
    let payment = Action::PayCosts {
        payment: [0, 0, 0, 1, 0, 0],
    };
    assert!(game.legal_actions().contains(&payment));
    act(&mut game, payment);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    settle(&mut game);
    assert!(game.move_object(giant, Zone::Graveyard).moved);
    assert_eq!(
        game.observe(opponent).next_untap_kind_locks,
        Some([0, 1 | 16])
    );

    let late_creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let late_artifact = put(&mut game, opponent, "Goldvein Pick", Zone::Battlefield);
    let land = put(&mut game, opponent, "Mountain", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), actor, None);
    for id in [late_creature, late_artifact, land, stolen] {
        game.state.objects[id as usize].tapped = true;
    }
    game.untap_objects(&[late_artifact], untap_rules::UntapCause::Effect);
    assert!(!game.object_view(late_artifact).tapped);
    game.state.objects[late_artifact as usize].tapped = true;
    for next in [opponent, actor, opponent] {
        game.begin_step(Step::End);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, next);
        assert!(game.observe(next).next_untap_kind_locks.is_none());
        if next == actor || game.state.turn == 4 {
            assert!(game.object_view(late_creature).tapped);
            assert!(game.object_view(late_artifact).tapped);
            assert!(!game.object_view(land).tapped);
        }
    }
    assert!(!game.object_view(stolen).tapped);
    assert!(!game.object_view(late_creature).tapped);
    assert!(!game.object_view(late_artifact).tapped);
}

const ICE_KEEPER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        snow: true,
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(CounterKind::Ice),
        ),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastOpponentsIceExileWithSnowMana],
    }],
    ..CardRules::EMPTY
};

#[test]
fn ice_marks_only_the_countered_exile_branch_of_an_opposing_nontoken_death() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ICE_KEEPER)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let keeper = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    put(&mut game, actor, "Rest in Peace", Zone::Battlefield);
    let stolen = put(&mut game, actor, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), actor.other(), None);
    let original = game.object_ref(stolen);
    let shock = put(&mut game, actor, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(stolen)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let with_ice = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::ExileWithCounter {
            source: game.object_ref(keeper),
            counter: CounterKind::Ice,
        },
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == with_ice)
        .unwrap();
    let revision = game.revision();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor.other(), revision, index).unwrap();
    act(&mut game, with_ice);
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let exile = game.object_ref(stolen);
    assert_ne!(original, exile);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.counter_count(stolen, CounterKind::Ice), 1);
    reject(&mut game, Action::AnnounceExile { card: stolen });

    indexed.restore(&saved).unwrap();
    act(
        &mut indexed,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    settle(&mut indexed);
    assert_eq!(indexed.object_view(stolen).zone, Zone::Exile);
    assert_eq!(indexed.counter_count(stolen, CounterKind::Ice), 0);
    game.move_object(stolen, Zone::Hand);
    game.move_object(stolen, Zone::Exile);
    assert_ne!(game.object_ref(stolen), exile);
    assert_eq!(game.counter_count(stolen, CounterKind::Ice), 0);
}

#[test]
fn casting_an_ice_marked_spell_spends_only_snow_units_as_other_colors() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &ICE_KEEPER), (Card::Island, &SNOW_FOREST)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let keeper = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    let card = put(&mut game, actor.other(), "Grizzly Bears", Zone::Exile);
    let hand = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
    game.add_counter(card, CounterKind::Ice, 1);
    let colored = [0, 2, 0, 0, 0, 0];
    game.state.players[actor.index()].mana = colored;
    let announce = Action::AnnounceExile { card };
    reject(&mut game, announce.clone());
    let snow = put(&mut game, actor, "Island", Zone::Battlefield);
    assert!(game.legal_actions().contains(&announce));
    reject(&mut game, Action::AnnounceCast { card: hand });
    let mut departed = game.clone();
    assert!(departed.move_object(keeper, Zone::Graveyard).moved);
    reject(&mut departed, announce.clone());

    act(&mut game, announce);
    act(&mut game, Action::TapMana { card: snow });
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.snow_as_any_color, Some([0, 1, 0, 0, 0, 0]));
    assert!(!domain.contains([0, 1, 0, 0, 0, 0]));
    assert!(domain.contains(colored));
    let pay = Action::PayCosts { payment: colored };
    let index = game.legal_actions().iter().position(|a| *a == pay).unwrap();
    let revision = game.revision();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(&mut game, pay.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, pay);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let event = game
        .state
        .stack
        .last()
        .unwrap()
        .actual_cast_event()
        .unwrap();
    assert_eq!(event.snow_mana_spent, 1);
    assert_eq!(event.snow_colors, 1 << 1);
    assert_eq!(event.payment, colored);
    settle(&mut game);
    assert_eq!(game.object_view(card).controller, actor);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
}

const SNOW_ACTIVATION: CardRules = CardRules {
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    extras: &CardExtras {
        activation_snow_costs: &[(0, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SNOW_WATCHER: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SnowManaMatchingSpellColor(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::AddCastEntryCounters {
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn snow_payment_uses_exact_colored_lots_in_raw_and_indexed_branches() {
    let equipment = Card::from_name("Goldvein Pick").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::Forest, &SNOW_FOREST), (equipment, &SNOW_ACTIVATION)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let source = put(&mut game, actor, "Goldvein Pick", Zone::Battlefield);
    game.state.players[actor.index()].mana = [0, 2, 0, 0, 0, 0];
    let action = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, action.clone());

    let land = put(&mut game, actor, "Forest", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: land });
    assert!(
        game.observe(actor)
            .mana_lots
            .iter()
            .any(|lot| lot.snow_source)
    );
    act(&mut game, action);
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.snow.unwrap().required, 1);
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    let payment = Action::PayCosts {
        payment: [0, 1, 0, 0, 1, 0],
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == payment)
        .unwrap();
    let revision = game.revision();
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(&mut game, payment.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, payment);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[actor.index()].mana, [0, 1, 0, 0, 0, 0]);
    settle(&mut game);
    assert_eq!(game.state.players[actor.index()].life, 21);
}

#[test]
fn equal_color_allocations_record_snow_only_when_used() {
    let watcher = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &SNOW_FOREST),
        (Card::Island, &SNOW_FOREST),
        (watcher, &SNOW_WATCHER),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    put(&mut game, actor, "Goldvein Pick", Zone::Battlefield);
    game.state.players[actor.index()].mana = [0, 0, 0, 0, 1, 0];
    let forest = put(&mut game, actor, "Forest", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: forest });
    let elf = put(&mut game, actor, "Llanowar Elves", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: elf });
    pay(&mut game);
    assert!(matches!(game.state.pending, Pending::ManaLotSpend { .. }));

    let mut ordinary = game.clone();
    act(&mut ordinary, Action::ChooseManaLotSpend { amount: 0 });
    act(&mut game, Action::ChooseManaLotSpend { amount: 1 });
    let event = |branch: &Game| {
        branch
            .state
            .stack
            .iter()
            .find_map(|item| item.actual_cast_event())
            .unwrap()
    };
    assert_eq!(event(&ordinary).snow_mana_spent, 0);
    assert_eq!(event(&game).snow_mana_spent, 1);
    assert_eq!(event(&game).snow_colors, 1 << 4);
    assert_eq!(event(&ordinary).payment, event(&game).payment);
    settle(&mut ordinary);
    settle(&mut game);
    assert_eq!(ordinary.object_view(elf).counters.plus_one, 0);
    assert_eq!(game.object_view(elf).counters.plus_one, 1);

    let mut off_color = scenario(actor);
    put(&mut off_color, actor, "Goldvein Pick", Zone::Battlefield);
    off_color.state.players[actor.index()].mana = [0, 0, 0, 0, 2, 0];
    let island = put(&mut off_color, actor, "Island", Zone::Battlefield);
    act(&mut off_color, Action::TapMana { card: island });
    let archdruid = put(&mut off_color, actor, "Elvish Archdruid", Zone::Hand);
    cast(&mut off_color, archdruid, None);
    assert_eq!(event(&off_color).snow_mana_spent, 1);
    assert_eq!(event(&off_color).snow_colors, 1 << 1);
    settle(&mut off_color);
    assert_eq!(off_color.object_view(archdruid).counters.plus_one, 0);
}

#[test]
fn pauper_snow_land_cost_checks_control_supertype_and_land_type() {
    const RECLAIM: CardRules = CardRules {
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeSnowLand,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 2,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            ..SNOW_BOUNCER.activated[0]
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::Forest, &SNOW_FOREST),
        (Card::HillGiant, &SNOW_BOUNCER),
        (Card::from_name("Opt").unwrap(), &RECLAIM),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Opt", Zone::Graveyard);
    let plain = put(&mut g, p, "Mountain", Zone::Battlefield);
    let snow_creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let start = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, start.clone());
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.record_control(g.object_ref(land), p, None);
    act(&mut g, start);
    for invalid in [plain, snow_creature, enemy] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(land);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
}

#[test]
fn a_snow_land_test_requires_both_characteristics_on_the_same_permanent() {
    let p = Player::P0;
    let mut g = scenario(p);
    let unit = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let source = g.object_ref(unit);
    put(&mut g, p, "Island", Zone::Battlefield);
    put(&mut g, p, "Snow-Covered Plains", Zone::Battlefield);
    put(&mut g, p.other(), "Snow-Covered Island", Zone::Battlefield);
    let value = StatValue::ControlsSnowLandSubtype("Island");
    assert_eq!(g.stat_value(value, source, p), 0);
    put(&mut g, p, "Snow-Covered Island", Zone::Battlefield);
    put(&mut g, p, "Snow-Covered Island", Zone::Battlefield);
    assert_eq!(g.stat_value(value, source, p), 1);
}
