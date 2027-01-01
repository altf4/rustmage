//! Shared KTK event filters and live recipients, independent of set admission.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn fork(parent: Game, action: Action) -> Game {
    let actor = parent.actor().unwrap();
    let revision = parent.revision();
    let index = parent
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let checkpoint = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    act(&mut raw, action);
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    raw
}

const EXILE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsExiledFromYourGraveyard,
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::EventObjectCount,
        }],
    )],
    ..CardRules::EMPTY
};

#[test]
fn delve_counts_each_exiled_card_once_on_the_exact_observer() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE_OBSERVER)]);
    let mut game = scenario(P);
    let observer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let fuel = ["Forest", "Opt", "Hill Giant"].map(|name| put(&mut game, P, name, Zone::Graveyard));
    let enemy = put(&mut game, Q, "Forest", Zone::Graveyard);
    let spell = put(&mut game, P, "Gurmag Angler", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::BeginDelve);
    act(&mut game, Action::ChooseCastCost { clause: 0 });
    let illegal = game.object_ref(enemy);
    reject(&mut game, Action::ChooseDelver { object: illegal });
    for id in fuel {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseDelver { object });
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        assert!(game.state.pending_triggers.is_empty());
    }
    let payment = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayCosts { .. }))
        .unwrap();
    let mut game = fork(game, payment);
    for viewer in [P, Q] {
        let view = game.observe(viewer);
        assert_eq!(view.stack.len(), 2);
        assert_eq!(
            view.stack.last().unwrap().source().unwrap().object,
            game.object_ref(observer)
        );
    }
    assert!(
        fuel.iter()
            .all(|&id| game.object_view(id).zone == Zone::Exile)
    );
    let mut returned = game.clone();
    returned.move_object(observer, Zone::Exile);
    returned.move_object(observer, Zone::Battlefield);
    settle(&mut returned);
    assert_eq!(returned.counter_count(observer, CounterKind::PlusOne), 0);

    game.move_object(fuel[0], Zone::Hand);
    act(&mut game, Action::Pass);
    let mut game = fork(game, Action::Pass);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 3);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}

const EXILE_MIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Union(&[
                TargetRule::graveyard(0, TargetRelation::Any),
                TargetRule::permanent(0, TargetRelation::Any),
            ]),
            min: 1,
            max: 4,
        }),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};

#[test]
fn only_actual_exiles_from_the_observers_graveyard_count() {
    let spell_card = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &EXILE_OBSERVER),
        (spell_card, &EXILE_MIXED),
    ]);
    let mut game = scenario(Q);
    let observer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let own = put(&mut game, P, "Island", Zone::Graveyard);
    let prevented = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let enemy = put(&mut game, Q, "Forest", Zone::Graveyard);
    let permanent = put(&mut game, P, "Forest", Zone::Battlefield);
    let spell = spawn(&mut game, Q, spell_card, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[own, prevented, enemy, permanent].map(Target::Card),
    );
    with_prevented_zone_move(game.object_ref(prevented), || settle(&mut game));
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(prevented).zone, Zone::Graveyard);
    for id in [own, enemy, permanent] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    game.move_object(prevented, Zone::Hand);
    assert!(game.state.pending_triggers.is_empty());
    let mut blanked = game.clone();
    let reference = blanked.object_ref(observer);
    blanked.remove_abilities_exact(&[reference], reference, P, AnimationDuration::Permanent);
    let excluded = put(&mut blanked, P, "Forest", Zone::Graveyard);
    blanked.move_object(excluded, Zone::Exile);
    assert!(blanked.state.pending_triggers.is_empty());
    for _ in 0..2 {
        let id = put(&mut game, P, "Forest", Zone::Graveyard);
        game.move_object(id, Zone::Exile);
    }
    assert_eq!(game.state.pending_triggers.len(), 2);
}

const LIBRARY_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureCardsEnterYourGraveyardFromLibrary,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
const MILL_BOTH: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::mill(PlayerSet::Each, 3)]),
    ..CardRules::EMPTY
};

#[test]
fn library_creatures_trigger_once_per_committed_batch() {
    let mill = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &LIBRARY_OBSERVER), (mill, &MILL_BOTH)]);
    for redirect in [false, true] {
        let mut game = scenario(Q);
        spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
        if redirect {
            put(&mut game, P, "Rest in Peace", Zone::Battlefield);
        }
        let own =
            ["Hill Giant", "Forest", "Bear Cub"].map(|name| put(&mut game, Q, name, Zone::Library));
        let enemy = put(&mut game, P, "Bear Cub", Zone::Library);
        let spell = spawn(&mut game, Q, mill, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        let mut game = fork(game, Action::Pass);
        for id in own.into_iter().chain([enemy]) {
            assert_eq!(
                game.object_view(id).zone,
                if redirect {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        for viewer in [P, Q] {
            let view = game.observe(viewer);
            assert_eq!(view.stack.len(), usize::from(!redirect));
            if !redirect {
                let arrivals = view.stack[0].event_object.as_deref().unwrap();
                assert_eq!(arrivals.object, game.object_ref(own[2]));
                assert_eq!(
                    arrivals.semantic_objects.as_deref().unwrap().as_slice(),
                    &[DamageSourceRef::Object(game.object_ref(own[0]))]
                );
            }
        }
        if redirect {
            continue;
        }
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, 21);
        put(&mut game, P, "Bear Cub", Zone::Library);
        let spell = spawn(&mut game, Q, mill, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, 21);
        let hand = put(&mut game, Q, "Bear Cub", Zone::Hand);
        game.move_object(hand, Zone::Graveyard);
        assert!(game.state.pending_triggers.is_empty());
        for _ in 0..2 {
            let library = put(&mut game, Q, "Bear Cub", Zone::Library);
            game.move_object(library, Zone::Graveyard);
        }
        assert_eq!(game.state.pending_triggers.len(), 2);
    }
}

const ATTACK_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledNontokenCreatureAttacks,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn controlled_nontoken_attackers_have_no_minimum_power() {
    let observer = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &ATTACK_OBSERVER)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, observer, Zone::Battlefield);
    spawn(&mut game, Q, observer, Zone::Battlefield);
    let token = spawn(&mut game, P, Card::DrakeToken, Zone::Battlefield);
    let attackers = [Card::GrizzlyBears, Card::HillGiant]
        .map(|card| spawn(&mut game, P, card, Zone::Battlefield));
    game.state.objects[attackers[0] as usize].growth.power = i128::from(i32::MIN) - 10;
    assert!(game.stats(attackers[0]).power < i128::from(i32::MIN));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in attackers.into_iter().chain([token]) {
        act(&mut game, Action::Attack { card });
    }
    let mut game = fork(game, Action::FinishAttackers);
    let mut declared: Vec<_> = game
        .state
        .ordering_triggers
        .iter()
        .map(|trigger| {
            assert_eq!(trigger.source.unwrap().id, source);
            trigger.entering_object.unwrap().card
        })
        .collect();
    declared.sort_unstable();
    assert_eq!(declared, attackers);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

const COUNTER_UNTAP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::UntapControlledCreaturesWithPlusOneCountersDuringOtherUntapSteps,
        ],
    }],
    ..CardRules::EMPTY
};
const NEVER_UNTAP: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(UntapRestriction::All)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn other_untaps_sample_control_type_and_counters_once() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &COUNTER_UNTAP),
        (Card::HillGiant, &NEVER_UNTAP),
    ]);
    for player in [P, Q] {
        let mut game = scenario(player);
        let providers =
            [Card::GrizzlyBears; 2].map(|card| spawn(&mut game, player, card, Zone::Battlefield));
        let [first, second] = providers;
        let borrowed = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(borrowed), player);
        let ordinary = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let never = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let infantry = put(
            &mut game,
            player,
            "Thousand Moons Infantry",
            Zone::Battlefield,
        );
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let active = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        for id in [
            first, second, borrowed, ordinary, never, infantry, land, active,
        ] {
            game.state.objects[id as usize].tapped = true;
        }
        for id in [first, borrowed, never, infantry, land] {
            game.add_counter(id, CounterKind::PlusOne, 1);
        }
        game.add_counter(ordinary, CounterKind::Charge, 1);
        game.add_counter(never, CounterKind::Stun, 1);
        game.add_counter(infantry, CounterKind::Stun, 2);
        let refs = providers.map(|id| game.object_ref(id));
        let mut blanked = game.clone();
        blanked.remove_abilities_exact(&refs, refs[0], player, AnimationDuration::Permanent);
        for (mut branch, enabled) in [(blanked, false), (game, true)] {
            branch.state.step = Step::End;
            act(&mut branch, Action::Pass);
            let branch = fork(branch, Action::Pass);
            assert_eq!(branch.state.active, player.other());
            assert_eq!(branch.state.step, Step::Upkeep);
            for id in [first, borrowed] {
                assert_eq!(branch.object_view(id).tapped, !enabled);
            }
            for id in [second, ordinary, never, infantry, land] {
                assert!(branch.object_view(id).tapped);
            }
            assert!(!branch.object_view(active).tapped);
            assert_eq!(branch.counter_count(never, CounterKind::Stun), 1);
            assert_eq!(branch.counter_count(infantry, CounterKind::Stun), 1);
        }
    }
}

const FACE_DOWN_BONUS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledFaceDownCreatureBonus(
            Stats {
                power: 0,
                toughness: 1,
            },
        )],
    }],
    ..CardRules::EMPTY
};

fn hidden_creatures(game: &mut Game, player: Player, count: usize) -> Vec<CardId> {
    let ids: Vec<_> = (0..count)
        .map(|_| spawn(game, player, Card::GrizzlyBears, Zone::Library))
        .collect();
    let moves = ids
        .iter()
        .map(|&id| game.manifest_entry(game.object_ref(id), player).unwrap())
        .collect();
    game.stage_entries(moves, None);
    assert!(!game.advance_entries());
    ids
}

#[test]
fn face_down_bonus_tracks_current_status_and_projected_providers_privately() {
    use rustmage_core::engine::characteristic_query::CharacteristicQuery;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    let anthem = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(anthem, &FACE_DOWN_BONUS)]);
    let mut game = scenario(P);
    let own = hidden_creatures(&mut game, P, 1)[0];
    let enemy = hidden_creatures(&mut game, Q, 1)[0];
    let ordinary = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let sources = [anthem; 2].map(|card| spawn(&mut game, P, card, Zone::Battlefield));
    let object = game.object_ref(own);
    game.add_counter(own, CounterKind::PlusOne, 1);
    assert_eq!(stats(&game, own), (3, 5));
    for id in [enemy, ordinary] {
        assert_eq!(stats(&game, id), (2, 2));
    }
    for viewer in [P, Q] {
        let view = game.observe(viewer);
        for row in &view.face_down_permanents {
            let owner = if row.object == object { P } else { Q };
            assert_eq!(
                row.underlying,
                (owner == viewer).then_some(Card::GrizzlyBears)
            );
        }
    }
    let refs = sources.map(|id| game.object_ref(id));
    let mut blanked = game.clone();
    blanked.remove_abilities_exact(&refs, refs[0], P, AnimationDuration::Permanent);
    assert_eq!(stats(&blanked, own), (3, 3));
    let mut stolen = game.clone();
    stolen.change_controller(object, Q);
    assert_eq!(stats(&stolen, own), (3, 3));

    let before = game.snapshot();
    let goal = FundingGoal {
        actor: P,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let projected = FundingState::from_game(&game, &goal);
    assert_eq!(
        CharacteristicQuery::in_world(&projected)
            .stats(own)
            .toughness,
        5
    );
    assert!(
        projected.cost_departures(&refs[..1], Zone::Graveyard, &mut |world| {
            assert_eq!(CharacteristicQuery::in_world(world).stats(own).toughness, 4);
            true
        })
    );
    assert_eq!(game.snapshot(), before);

    let turn_up = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::BeginFaceUp { object: id, .. } if *id == object))
        .unwrap();
    let mut game = fork(game, turn_up);
    reject(&mut game, Action::PayFaceUp { payment: [0; 6] });
    let pay = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayFaceUp { .. }))
        .unwrap();
    let mut game = fork(game, pay);
    assert_eq!(game.object_ref(own), object);
    assert!(!game.is_face_down(object));
    assert_eq!(stats(&game, own), (3, 3));
    game.restore(&before).unwrap();
    assert_eq!(stats(&game, own), (3, 5));
    assert!(
        game.observe(Q)
            .face_down_permanents
            .iter()
            .any(|row| row.object == object && row.underlying.is_none())
    );
}

#[test]
fn static_recipients_scale_with_sources_and_hidden_armies() {
    let anthem = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[
        (anthem, &FACE_DOWN_BONUS),
        (Card::HillGiant, &COUNTER_UNTAP),
    ]);
    for (n, copies) in [(40, 1), (40, 40), (171, 1), (171, 171)] {
        let mut game = scenario(Q);
        let ids = hidden_creatures(&mut game, P, n);
        let mut providers = Vec::new();
        for _ in 0..copies {
            providers.push(spawn(&mut game, P, anthem, Zone::Battlefield));
            spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
        }
        for &id in &ids {
            game.add_counter(id, CounterKind::PlusOne, 1);
            game.state.objects[id as usize].tapped = true;
        }
        for attacking in [false, true] {
            if attacking {
                game.move_object(providers[0], Zone::Graveyard);
                game.state.active = P;
                game.state.step = Step::Blockers;
                for &card in &ids {
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            let expected = 3 + copies as i128 - i128::from(attacking);
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| assert_eq!(stats(&game, ids[0]), (3, expected)))
                .expect("one stat lookup can scan the board once");
            Game::take_layered_stat_work();
            Game::take_relation_reads();
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    let query = game.characteristic_query();
                    for &id in &ids {
                        assert_eq!(
                            query.stats(id),
                            Stats {
                                power: 3,
                                toughness: expected
                            }
                        );
                    }
                    if attacking {
                        assert!(game.other_untap_step_objects().is_empty());
                    } else {
                        assert_eq!(game.other_untap_step_objects(), ids);
                    }
                })
            })
            .expect("one indexed visit must cover the army");
            let (visits, _) = Game::take_layered_stat_work();
            assert!(
                visits <= 2 * n,
                "{visits} provider visits for {n} recipients"
            );
            let reads = Game::take_relation_reads();
            assert!(reads <= 2 * n, "{reads} relation reads for {n} recipients");
        }
    }
}
