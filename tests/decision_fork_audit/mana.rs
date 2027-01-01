use super::*;

#[test]
fn opposing_odd_mana_values_replay_a_sparse_x_choice() {
    const RESTRICTION: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentSpellsMustHaveOddManaValue],
        }],
        ..opener(3, 3)
    };
    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Stonecoil Serpent"])
        .other(&["Hill Giant"])
        .rules("Hill Giant", &RESTRICTION)
        .start(&mut audit);
    let source = trial.id("Stonecoil Serpent");
    trial.announce("Stonecoil Serpent");
    assert_eq!(trial.kind(), K::X);
    assert!(trial.game().observe(P1).x_choice.is_none());
    let x = |value| Action::ChooseX { value };
    trial.reject(x(2));
    trial.act(x(3));
    trial.pay();
    trial.pass();
    assert_eq!(trial.game().counter_count(source, CounterKind::PlusOne), 3);
}

pub(super) fn exercise(audit: &mut Audit) {
    manual_filter(audit);
    waiting_trigger(audit);
    super::dom_black_red::exercise_nested_sacrifice_mana(audit);
    variable_cost(audit);
    riot_payment(audit);
    land_tap_bonus(audit);
    land_mana_replacement(audit);
    expiry(audit);
    let mut t = Deal::new(&[])
        .companion("Keruga, the Macrosage")
        .begin(audit);
    t.act(Action::ChooseCompanion { index: Some(0) });
    t.act(Action::ChooseCompanion { index: None });
    t.open();
    t.act(Action::BeginCompanion);
    t.mana();
    t.act(Action::AbortCompanion);
    t.act(Action::ChooseManaRollback { keep: true });
}

fn manual_filter(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 0, 0, 2, 0,
            ]))])
        }],
        ..opener(1, 1)
    };
    let mut t = Deal::new(&["Nyxborn Courser", "Unknown Shores", "Hill Giant"])
        .rules("Hill Giant", &SOURCE)
        .begin(audit);
    t.act(Action::Keep);
    t.act(Action::Keep);
    let generator = t.id("Hill Giant");
    t.pick(|a| matches!(a, Action::BeginOnBattlefield { object } if object.card == generator));
    t.act(Action::FinishOpeningHand);
    t.open();
    t.land("Unknown Shores");
    t.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == generator));
    t.reject(Action::AnnounceCast {
        card: t.id("Nyxborn Courser"),
    });
    let white = [1, 0, 0, 0, 0, 0];
    let green = [0, 0, 0, 0, 1, 0];
    t.act(Action::AnnounceMana {
        card: t.id("Unknown Shores"),
        ability: 1,
        counter_payment: Counters::default(),
        production: white,
    });
    // The player chooses which color to preserve for the future spell.
    let domain = t.game().legal_action_space().mana_payment.unwrap();
    assert!(domain.contains(white) && domain.contains(green));
    t.reject(Action::PayCosts { payment: [0; 6] });
    t.act(Action::PayCosts { payment: green });
    t.announce("Nyxborn Courser");
    t.pay();
}

// The mana resolves immediately. The tap trigger cannot go on the stack
// until payment completes, and must survive a fork of the payment itself.
fn waiting_trigger(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([1; 6]))])
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        }],
        ..opener(1, 1)
    };
    let mut t = Deal::new(&["Opt", "Hill Giant"])
        .rules("Hill Giant", &SOURCE)
        .begin(audit);
    t.open();
    let source = t.id("Hill Giant");
    t.announce("Opt");
    t.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == source));
    assert_eq!(t.game().state.pending_triggers.len(), 1);
    assert_eq!(t.kind(), K::PayCosts);
    t.pay();
    assert_eq!(t.game().observe(P0).stack.len(), 2);
    t.pass();
    let view = t.game().observe(P0);
    assert_eq!(view.players[0].life, 21);
    assert_eq!(view.stack.len(), 1);
}

fn variable_cost(audit: &mut Audit) {
    const SPLIT: CardRules = spell(&[Instruction::add_mana(
        ManaUnit::Split(ChoiceColor::Blue, ChoiceColor::Green),
        AmountValue::Fixed(200),
    )]);
    const TAGGED: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 180, 0, 0, 0, 0]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::Unrestricted,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Turn,
                },
            })])
        }],
        ..opener(2, 2)
    };
    const X: CardRules = CardRules {
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..spell(&[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )])
    };
    let mut t = Deal::new(&["Opt", "Shock", "Grizzly Bears"])
        .rules("Opt", &SPLIT)
        .rules("Shock", &X)
        .rules("Grizzly Bears", &TAGGED)
        .start(audit);
    t.resolve("Opt");
    let split = |b, g| Action::ChooseMana {
        production: [0, b, 0, 0, g, 0],
    };
    t.raw(split(117, 83), split(117, 84));
    t.act(split(200, 0));
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.announce("Shock");
    let maximum = t.game().x_choice().unwrap().intervals[0].maximum;
    t.raw(
        Action::ChooseX { value: 90 },
        Action::ChooseX { value: maximum + 1 },
    );
    let x = maximum / 2;
    t.act(Action::ChooseX { value: x });
    let pay = |blue| Action::PayCosts {
        payment: [8, blue, 0, 1, 0, 0],
    };
    t.raw(pay(x - 8), pay(x - 9));
    t.pay();
    let range = t.game().legal_action_space().mana_lot_spend.unwrap();
    let spend = |amount| Action::ChooseManaLotSpend { amount };
    t.raw(spend(range.minimum + 17), spend(range.maximum + 1));
    t.first(K::ManaLotSpend);
}

fn riot_payment(audit: &mut Audit) {
    const PRODUCER: CardRules = spell(&[Instruction::AddMana(ManaProduction::Tagged {
        production: &ManaProduction::Fixed([0, 0, 0, 0, 1, 0]),
        quality: &ManaQuality {
            restriction: ManaRestriction::Unrestricted,
            spell_bonus: ManaSpellBonus::CreatureSpellRiot,
            retention: ManaRetention::Step,
        },
    })]);
    let mut t = Deal::new(&["Opt", "Llanowar Elves"])
        .rules("Opt", &PRODUCER)
        .start(audit);
    t.resolve("Opt");
    t.announce("Llanowar Elves");
    t.pay();
    assert_eq!(t.kind(), K::ManaLotSpend);
    while t.kind() == K::ManaLotSpend {
        let game = t.game();
        let range = game.legal_action_space().mana_lot_spend.unwrap();
        let tagged = game.observe(P0).mana_lots.iter().any(|lot| {
            lot.lot == range.lot && lot.spell_bonus == ManaSpellBonusView::CreatureSpellRiot
        });
        let amount = if tagged { range.maximum } else { range.minimum };
        t.act(Action::ChooseManaLotSpend { amount });
    }
    t.pass();
    t.first(K::EntryRiot);
}

fn land_tap_bonus(audit: &mut Audit) {
    const BONUS: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus],
        }],
        ..CardRules::EMPTY
    };
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                0, 1, 0, 0, 0, 1,
            ]))])
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Goblin Piker", "Evolving Wilds"])
        .rules("Goblin Piker", &BONUS)
        .rules("Evolving Wilds", &LAND)
        .start(audit);
    t.resolve("Goblin Piker");
    t.land("Evolving Wilds");
    let land = t.id("Evolving Wilds");
    t.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == land));
    t.first(K::EffectMana);
}

fn expiry(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ExpiringManaBecomesBlack,
                StaticAbilityFragment::ExpiringManaBecomesRed,
                StaticAbilityFragment::ExpiringManaBecomesColorless,
            ],
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub"])
        .rules("Bear Cub", &PROVIDER)
        .start(audit);
    t.pass();
    assert_eq!(t.kind(), K::ManaExpiryReplacement);
    t.act(Action::ChooseColorlessManaExpiryReplacement);
}

#[test]
fn public_commander_funds_a_spell_in_a_reconstructed_world() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::CommanderIdentity)])
        }],
        ..CardRules::EMPTY
    };
    let commander = named("Glissa Sunslayer");
    let land = named("Fabled Passage");
    let _rules = fixture_rules::activate(&[(land, &LAND)]);
    let decks = [
        vec![
            land,
            commander,
            named("Llanowar Elves"),
            named("Opt"),
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
        vec![Card::Island; 7],
    ];
    let outside = OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![Card::Shock], vec![commander]],
    };
    let mut host = SearchGame::new_with_outside_and_commanders(
        Config {
            decks: decks.clone(),
            seed: 41,
            starting_player: P0,
            deck_rules: DeckRules::Freeform,
        },
        outside.clone(),
        [Some(commander), None],
        true,
    )
    .unwrap();
    let mut other = Vec::new();
    for _ in 0..12 {
        let game = host.game();
        let actor = game.actor().unwrap();
        if game.state.step == Step::Main1 && game.state.pending == Pending::Priority {
            break;
        }
        let action = match game.state.pending {
            Pending::CompanionChoice { .. } => Action::ChooseCompanion { index: None },
            Pending::OpeningHand { .. } => Action::FinishOpeningHand,
            Pending::Mulligan(_) => Action::Keep,
            _ => Action::Pass,
        };
        if actor == P1 {
            other.push(action.clone())
        }
        host.apply(actor, action).unwrap();
    }
    host.apply(P0, Action::PlayLand { card: 0 }).unwrap();
    assert!(
        !host
            .game()
            .legal_actions()
            .contains(&Action::AnnounceCast { card: 3 })
    );
    host.apply(P0, Action::AnnounceCast { card: 2 }).unwrap();
    let position = host.search_position(P0, host.game().revision()).unwrap();
    assert_eq!(position.commanders(), [Some(commander), None]);
    assert_eq!(position.outside(), &[Card::Shock]);
    let mut world = SearchGame::from_hypothesis(
        &position,
        Hypothesis::new(decks.clone(), 41, other.clone()).with_outside(outside.clone()),
        83,
    )
    .unwrap();
    let green = [0, 0, 0, 0, 1, 0];
    let action = Action::ActivateMana {
        card: 0,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: green,
    };
    let before = world.snapshot();
    let index = world
        .game()
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = world.clone();
    indexed
        .apply_index(P0, world.game().revision(), index)
        .unwrap();
    world.apply(P0, action).unwrap();
    assert_eq!(indexed.snapshot(), world.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    world
        .apply(P0, Action::PayCosts { payment: green })
        .unwrap();
    assert_eq!(world.game().object_view(2).zone, Zone::Stack);
    let mut missing = decks;
    missing[0][1] = Card::Forest;
    assert!(
        SearchGame::from_hypothesis(
            &position,
            Hypothesis::new(missing, 41, other).with_outside(outside),
            83
        )
        .is_err()
    );
}

fn land_mana_replacement(audit: &mut Audit) {
    const CAP: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LimitLandManaToOneColorless],
        }],
        ..opener(2, 2)
    };
    const TRIPLE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledTapManaMultiplier(3)],
        }],
        ..opener(2, 2)
    };
    const LAND: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 2, 0,
            ]))])
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Unknown Shores", "Grizzly Bears", "Bear Cub", "Hill Giant"])
        .rules("Unknown Shores", &LAND)
        .rules("Grizzly Bears", &CAP)
        .rules("Bear Cub", &TRIPLE)
        .rules("Hill Giant", &TRIPLE)
        .begin(audit);
    t.open();
    t.land("Unknown Shores");
    let land = t.id("Unknown Shores");
    let cap = t.id("Grizzly Bears");
    t.pick(|action| matches!(action, Action::ActivateMana { card, .. } if *card == land));
    assert_eq!(t.kind(), K::ManaProductionReplacement);
    assert_eq!(t.game().actor(), Some(P0));
    let production = t.game().observe(P1).mana_production_replacement.unwrap();
    assert_eq!(production.player, P0);
    assert_eq!(production.source, t.game().object_ref(land));
    assert_eq!(production.production, [0, 0, 0, 0, 2, 0]);
    let first_factor = t.id("Bear Cub");
    t.pick(|action| {
        matches!(action, Action::ChooseReplacement { source, .. } if source.card == first_factor)
    });
    assert_eq!(t.kind(), K::ManaProductionReplacement);
    let view = t.game().observe(P0);
    assert_eq!(view.players[0].mana, [0; 6]);
    assert_eq!(
        view.mana_production_replacement.unwrap().production,
        [0, 0, 0, 0, 6, 0]
    );
    t.pick(
        |action| matches!(action, Action::ChooseReplacement { source, .. } if source.card == cap),
    );
    assert_eq!(t.game().observe(P0).players[0].mana, [0, 0, 0, 0, 0, 3]);
}
