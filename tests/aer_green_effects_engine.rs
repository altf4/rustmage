use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const AID: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 1,
                    artifact_enchantment_or_token: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::PreventCombatDamageFromRememberedPermanents,
        ],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, source: CardId) {
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(*action,
                Action::Activate { card, ability: 0, .. }
                    | Action::AnnounceActivate { card, ability: 0, .. }
                    if card == source)
        })
        .expect("legal activation of the exact source");
    act(game, action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn fight_through_combat(game: &mut Game, attackers: &[CardId]) {
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    for _ in 0..32 {
        if game.state.step == Step::Main2 && game.state.pending == Pending::Priority {
            return;
        }
        if game.legal_actions().contains(&Action::FinishBlockers) {
            act(game, Action::FinishBlockers);
        } else {
            act(game, Action::Pass);
        }
    }
    panic!("combat did not reach the second main phase");
}

#[test]
fn untargeted_combat_prevention_uses_the_chosen_exact_dealer_until_cleanup() {
    let fixture = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &AID)]);
    let caster = Player::P0;
    let enemy = caster.other();
    let mut game = scenario(enemy);
    let aid = spawn(&mut game, caster, fixture, Zone::Battlefield);
    let dealer = put(&mut game, enemy, "Carnage Tyrant", Zone::Battlefield);
    let other_dealer = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut game,
        enemy,
        "Samut, Voice of Dissent",
        Zone::Battlefield,
    );
    let forest = put(&mut game, enemy, "Forest", Zone::Battlefield);
    let victim = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let bite = put(&mut game, enemy, "Rabid Bite", Zone::Hand);
    let blink = put(&mut game, enemy, "Cloudshift", Zone::Hand);

    act(&mut game, Action::Pass);
    activate(&mut game, aid);
    assert_eq!(game.object_view(aid).zone, Zone::Graveyard);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(caster));
    let forest = game.object_ref(forest);
    reject(&mut game, Action::ChooseEffectObject { object: forest });
    let original = game.object_ref(dealer);
    act(&mut game, Action::ChooseEffectObject { object: original });
    settle(&mut game);

    announce(
        &mut game,
        bite,
        &[Target::Card(dealer), Target::Card(victim)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let mut new_incarnation = game.clone();
    cast(&mut new_incarnation, blink, Some(Target::Card(dealer)));
    settle(&mut new_incarnation);
    assert_ne!(new_incarnation.object_ref(dealer), original);

    fight_through_combat(&mut game, &[dealer, other_dealer]);
    fight_through_combat(&mut new_incarnation, &[dealer, other_dealer]);
    assert_eq!(game.state.players[caster.index()].life, 18);
    assert_eq!(new_incarnation.state.players[caster.index()].life, 11);
}

const MASTER_OF_METAL: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(-8),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::GainControlOfTargetPlayersPermanents { kinds: 1 | 16 }],
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn targeted_opponent_control_takes_one_live_union_with_linear_batch_work() {
    let walker = Card::from_name("Karn, Scion of Urza").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &MASTER_OF_METAL)]);
    let caster = Player::P0;
    let enemy = caster.other();
    for width in [12, 48] {
        let mut game = scenario(caster);
        let source = spawn(&mut game, caster, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 8);
        let temporary = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
        let treason = put(&mut game, caster, "Act of Treason", Zone::Hand);
        let enemy_land = put(&mut game, enemy, "Island", Zone::Battlefield);
        let own_creature = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
        let mut cohort = vec![put(&mut game, enemy, "Carnage Tyrant", Zone::Battlefield)];
        for index in 1..width {
            let name = [
                "Mind Stone",
                "Gingerbrute",
                "Grizzly Bears",
                "High-Speed Hoverbike",
            ][index % 4];
            cohort.push(put(&mut game, enemy, name, Zone::Battlefield));
        }
        cast(&mut game, treason, Some(Target::Card(temporary)));
        settle(&mut game);
        assert_eq!(game.object_view(temporary).controller, caster);

        activate(&mut game, source);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(caster),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(enemy),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        Game::take_control_batch_rows();
        pass_pair(&mut game);
        let rows = Game::take_control_batch_rows();

        for &id in &cohort {
            assert_eq!(game.object_view(id).controller, caster);
        }
        assert_eq!(game.object_view(enemy_land).controller, enemy);
        assert_eq!(game.object_view(own_creature).controller, caster);
        assert_eq!(game.object_view(temporary).controller, caster);
        assert_eq!(
            game.state.controls.as_ref().unwrap().effects.len(),
            width + 1
        );

        let turn = game.state.turn;
        for _ in 0..40 {
            if game.state.turn != turn && game.state.step == Step::Main1 {
                break;
            }
            let action = if game.state.pending == Pending::Attackers {
                Action::FinishAttackers
            } else {
                Action::Pass
            };
            act(&mut game, action);
        }
        assert_eq!(game.state.active, enemy);
        assert_eq!(game.object_view(temporary).controller, enemy);
        for id in cohort {
            assert_eq!(game.object_view(id).controller, caster);
        }
        assert!(
            rows <= 16 * (width + 1) + 64,
            "{width} recipients: {rows} control rows"
        );
    }
}

const BANDAR: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: InitialCounters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::ChooseAmountToMoveCountersFromSource(
            CounterKind::PlusOne,
        )],
    }],
    ..CardRules::EMPTY
};

fn bind_upkeep_counter_transfer(game: &mut Game, source: CardId, target: CardId) {
    for _ in 0..36 {
        if matches!(game.state.pending, Pending::Targets { .. }) {
            reject(
                game,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
            act(
                game,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            assert_eq!(game.state.step, Step::Upkeep);
            return;
        }
        match &game.state.pending {
            Pending::Attackers => act(game, Action::FinishAttackers),
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }));
            }
            Pending::Priority => act(game, Action::Pass),
            other => panic!("unexpected upkeep continuation {other:?}"),
        }
    }
    panic!("did not reach the upkeep trigger's target");
}

#[test]
fn upkeep_counter_transfer_chooses_a_bounded_live_amount_and_preserves_exact_objects() {
    let fixture = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &BANDAR)]);
    let player = Player::P0;
    let mut ready = scenario(player);
    let source = spawn(&mut ready, player, fixture, Zone::Hand);
    let target = put(&mut ready, player, "Hill Giant", Zone::Battlefield);
    let plains = put(&mut ready, player, "Plains", Zone::Battlefield);
    let blink = put(&mut ready, player, "Cloudshift", Zone::Hand);
    cast(&mut ready, source, None);
    settle(&mut ready);
    assert_eq!(ready.counter_count(source, CounterKind::PlusOne), 2);

    let extra = u64::from(u32::MAX) + 23;
    let maximum = extra + 2;
    ready.add_counter(source, CounterKind::PlusOne, extra);
    put(&mut ready, player, "Conclave Mentor", Zone::Battlefield);

    let mut prohibited = ready.clone();
    put(&mut prohibited, player, "Solemnity", Zone::Battlefield);
    bind_upkeep_counter_transfer(&mut prohibited, source, target);
    settle(&mut prohibited);
    assert_eq!(
        prohibited.counter_count(source, CounterKind::PlusOne),
        maximum
    );
    assert_eq!(prohibited.counter_count(target, CounterKind::PlusOne), 0);

    bind_upkeep_counter_transfer(&mut ready, source, target);
    for blinked in [source, target] {
        let mut branch = ready.clone();
        let original = branch.object_ref(blinked);
        act(&mut branch, Action::TapMana { card: plains });
        cast(&mut branch, blink, Some(Target::Card(blinked)));
        settle(&mut branch);
        assert_ne!(branch.object_ref(blinked), original);
        assert_eq!(branch.counter_count(target, CounterKind::PlusOne), 0);
        let retained = if blinked == source { 3 } else { maximum };
        assert_eq!(branch.counter_count(source, CounterKind::PlusOne), retained);
    }

    pass_pair(&mut ready);
    assert_eq!(ready.state.pending, Pending::SourceCounterAmount { player });
    let hint = ready.observe(player).source_counter_choice.unwrap();
    assert_eq!(hint.source, ready.object_ref(source));
    assert_eq!(hint.kind, CounterKind::PlusOne);
    assert_eq!(
        (hint.minimum, hint.maximum, hint.values),
        (0, maximum, None)
    );
    assert!(
        ready
            .observe(player.other())
            .source_counter_choice
            .is_none()
    );
    let available: Vec<_> = ready
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::ChooseSourceCounterAmount { amount } => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(available, [0, maximum / 2, maximum]);
    reject(
        &mut ready,
        Action::ChooseSourceCounterAmount {
            amount: maximum + 1,
        },
    );

    let mut decline = ready.clone();
    act(
        &mut decline,
        Action::ChooseSourceCounterAmount { amount: 0 },
    );
    settle(&mut decline);
    assert_eq!(decline.counter_count(source, CounterKind::PlusOne), maximum);
    assert_eq!(decline.counter_count(target, CounterKind::PlusOne), 0);

    let amount = maximum - 1;
    act(&mut ready, Action::ChooseSourceCounterAmount { amount });
    settle(&mut ready);
    assert_eq!(ready.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(
        ready.counter_count(target, CounterKind::PlusOne),
        amount + 1
    );
}

const TOUCH: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 16,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 16,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreature,
                creature_types: &[],
                colors: &[],
                base: Some((5, 5)),
            },
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 16,
            subject: DepartureSubject::AttachedToSource,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attached_artifact_returns_after_leaving_as_a_noncreature_including_a_shared_wipe() {
    let fixture = Card::from_name("Zoetic Glyph").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &TOUCH)]);
    let caster = Player::P0;
    let owner = caster.other();
    let mut game = scenario(caster);
    let artifact = put(&mut game, owner, "Mind Stone", Zone::Battlefield);
    let aura = spawn(&mut game, caster, fixture, Zone::Hand);
    let sugar = put(&mut game, caster, "Sugar Coat", Zone::Hand);
    let disenchant = put(&mut game, caster, "Disenchant", Zone::Hand);
    let cleanse = put(&mut game, caster, "Planar Cleansing", Zone::Hand);
    let exile = put(&mut game, caster, "Cling to Dust", Zone::Hand);

    cast(&mut game, aura, Some(Target::Card(artifact)));
    settle(&mut game);
    let live = game.object_view(artifact);
    assert!(live.is_creature());
    assert_eq!((live.power, live.toughness), (5, 5));
    cast(&mut game, sugar, Some(Target::Card(artifact)));
    settle(&mut game);
    let live = game.object_view(artifact);
    assert!(!live.is_creature());
    assert_ne!(live.kinds & 16, 0);
    assert_eq!(game.object_view(aura).attached_to, Some(live.reference));
    assert_eq!(game.object_view(sugar).attached_to, Some(live.reference));

    let mut destroyed = game.clone();
    cast(&mut destroyed, disenchant, Some(Target::Card(artifact)));
    pass_pair(&mut destroyed);
    assert_eq!(destroyed.object_view(artifact).zone, Zone::Graveyard);
    let arrival = destroyed.object_ref(artifact);
    let trigger = destroyed
        .state
        .stack
        .last()
        .expect("the Aura sees the departure");
    assert!(trigger.targets.is_empty());
    assert_eq!(trigger.return_link.as_ref().unwrap().object, arrival);
    let mut departed_again = destroyed.clone();
    cast(&mut departed_again, exile, Some(Target::Card(artifact)));
    settle(&mut departed_again);
    assert_eq!(departed_again.object_view(artifact).zone, Zone::Exile);
    settle(&mut destroyed);
    assert_eq!(destroyed.object_view(artifact).zone, Zone::Hand);
    assert_eq!(destroyed.object_view(artifact).controller, owner);

    let mut detached = game.clone();
    cast(&mut detached, disenchant, Some(Target::Card(aura)));
    settle(&mut detached);
    cast(&mut detached, cleanse, None);
    settle(&mut detached);
    assert_eq!(detached.object_view(artifact).zone, Zone::Graveyard);

    cast(&mut game, cleanse, None);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Hand);
    assert_eq!(game.object_view(artifact).controller, owner);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}

const INTIMATIONS: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::PlaneswalkerSubtype("Bolas"),
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileSourceFromZone(TargetZone::Graveyard),
            Instruction::AddCastEntryCounters {
                kind: CounterKind::Loyalty,
                amount: AmountValue::Fixed(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_cast_watch_marks_only_the_owners_exact_bolas_planeswalker_spell() {
    let fixture = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &INTIMATIONS)]);
    let caster = Player::P0;
    let enemy = caster.other();
    let mut game = scenario(caster);
    let sources = [0; 2].map(|_| spawn(&mut game, caster, fixture, Zone::Graveyard));
    let wrong_owner = spawn(&mut game, enemy, fixture, Zone::Graveyard);
    let wrong_zone = spawn(&mut game, caster, fixture, Zone::Hand);
    let other_walker = put(&mut game, caster, "Karn, Scion of Urza", Zone::Hand);
    let dragon = put(&mut game, caster, "Nicol Bolas, the Ravager", Zone::Hand);
    let bolas = put(&mut game, caster, "Nicol Bolas, God-Pharaoh", Zone::Hand);
    let bounce = put(&mut game, enemy, "Unsubstantiate", Zone::Hand);
    let negate = put(&mut game, enemy, "Negate", Zone::Hand);
    let graveyard_exile = put(&mut game, enemy, "Cling to Dust", Zone::Hand);

    for rejected_spell in [other_walker, dragon] {
        let mut mismatch = game.clone();
        cast(&mut mismatch, rejected_spell, None);
        assert_eq!(mismatch.state.pending, Pending::Priority);
        assert_eq!(mismatch.state.stack.len(), 1);
        assert!(
            sources
                .iter()
                .all(|&id| mismatch.object_view(id).zone == Zone::Graveyard)
        );
    }

    cast(&mut game, bolas, None);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    let cast_spell = game.object_ref(bolas);
    for trigger in &game.state.stack[1..] {
        assert!(trigger.targets.is_empty());
        assert_eq!(trigger.cast_event.as_ref().unwrap().object, cast_spell);
    }

    let mut countered = game.clone();
    act(&mut countered, Action::Pass);
    cast(&mut countered, negate, Some(Target::Spell(bolas)));
    settle(&mut countered);
    assert_eq!(countered.object_view(bolas).zone, Zone::Graveyard);
    assert!(countered.state.cast_entry_counters.is_none());
    assert!(
        sources
            .iter()
            .all(|&id| countered.object_view(id).zone == Zone::Exile)
    );

    let mut source_missing = game.clone();
    act(&mut source_missing, Action::Pass);
    cast(
        &mut source_missing,
        graveyard_exile,
        Some(Target::Card(sources[0])),
    );
    settle(&mut source_missing);
    assert_eq!(source_missing.counter_count(bolas, CounterKind::Loyalty), 9);

    pass_pair(&mut game);
    pass_pair(&mut game);
    let receipts = game.state.cast_entry_counters.as_ref().unwrap();
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].spell, cast_spell);
    assert_eq!(receipts[0].kind, CounterKind::Loyalty);
    assert_eq!(receipts[0].amount, 2);
    assert!(
        sources
            .iter()
            .all(|&id| game.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(wrong_owner).zone, Zone::Graveyard);
    assert_eq!(game.object_view(wrong_zone).zone, Zone::Hand);

    let mut recast = game.clone();
    act(&mut recast, Action::Pass);
    cast(&mut recast, bounce, Some(Target::Spell(bolas)));
    settle(&mut recast);
    assert_eq!(recast.object_view(bolas).zone, Zone::Hand);
    assert!(recast.state.cast_entry_counters.is_none());
    cast(&mut recast, bolas, None);
    assert_ne!(recast.object_ref(bolas), cast_spell);
    settle(&mut recast);
    assert_eq!(recast.counter_count(bolas, CounterKind::Loyalty), 7);

    settle(&mut game);
    assert_eq!(game.object_view(bolas).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(bolas, CounterKind::Loyalty), 9);
    assert!(game.state.cast_entry_counters.is_none());
}

#[test]
fn mass_control_keeps_unrelated_writes_out_of_an_active_control_dependency_graph() {
    let walker = Card::from_name("Karn, Scion of Urza").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &MASTER_OF_METAL)]);
    let caster = Player::P0;
    let enemy = caster.other();
    let mut work = Vec::new();
    for width in [16, 48] {
        let mut game = scenario(enemy);
        let ultimate = spawn(&mut game, caster, walker, Zone::Battlefield);
        game.add_counter(ultimate, CounterKind::Loyalty, 8);
        let linked = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let flayer = put(&mut game, enemy, "Mind Flayer", Zone::Hand);
        let moon = put(&mut game, enemy, "Imprisoned in the Moon", Zone::Hand);
        let cohort: Vec<_> = (0..width)
            .map(|_| put(&mut game, enemy, "Mind Stone", Zone::Battlefield))
            .collect();

        cast(&mut game, flayer, None);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(linked),
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(linked).controller, enemy);

        cast(&mut game, moon, Some(Target::Card(linked)));
        settle(&mut game);
        let land = game.object_view(linked);
        assert_eq!(land.kinds, 2);
        assert_eq!(land.controller, enemy);

        let turn = game.state.turn;
        for _ in 0..40 {
            if game.state.active == caster && game.state.step == Step::Main1 {
                break;
            }
            let action = match game.state.pending {
                Pending::Attackers => Action::FinishAttackers,
                Pending::Blockers => Action::FinishBlockers,
                Pending::Priority => Action::Pass,
                other => panic!("unexpected turn continuation {other:?}"),
            };
            act(&mut game, action);
        }
        assert_eq!(game.state.turn, turn + 1);
        assert_eq!(game.state.active, caster);
        assert_eq!(game.state.step, Step::Main1);

        activate(&mut game, ultimate);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(enemy),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        Game::take_control_batch_rows();
        pass_pair(&mut game);
        work.push((width, Game::take_control_batch_rows()));

        assert_eq!(game.object_view(flayer).controller, caster);
        assert!(
            cohort
                .into_iter()
                .all(|id| game.object_view(id).controller == caster)
        );
        let returned = game.object_view(linked);
        assert_eq!(returned.reference, land.reference);
        assert_eq!(returned.controller, caster);
        assert_eq!(returned.kinds, 2);
        assert_eq!(
            game.state.controls.as_ref().unwrap().effects.len(),
            width + 1
        );
    }

    for (width, rows) in work {
        assert!(
            rows <= 30 * (width + 1) + 256,
            "{width} ordinary recipients: {rows} control rows"
        );
    }
}
