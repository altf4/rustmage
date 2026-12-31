//! Pre-event permanent death filters and power-qualified draw packets.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::engine::*;

const BATCH_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDepartureBatch(
            DepartureRule {
                kinds: 1 | 16,
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                ..DepartureRule::DIES
            },
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
const MUTANT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Mutant"],
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::DeathEventPower,
        )],
    }],
    ..CardRules::EMPTY
};
const SELF_OR_GOBLIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Goblin"],
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            nontoken: true,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
const EXCLUSION_SWEEP: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyOtherPermanentsExcept {
            kinds: 2 | 16,
            subtype: "Elf",
        }],
    }],
    ..CardRules::EMPTY
};
const EXCLUSION_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
            kinds: 1 | 32,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::ControlledBy {
                players: PlayerSet::Each,
                kinds: 1 | 16,
            },
            predicates: &[],
            effect: BattlefieldGroupEffect::Destroy,
        }],
    ),
    ..CardRules::EMPTY
};

fn packets(g: &Game, source: CardId) -> Vec<&SpellView> {
    g.state
        .stack
        .iter()
        .chain(&g.state.pending_triggers)
        .chain(&g.state.ordering_triggers)
        .filter(|item| {
            item.kind == StackKind::TriggeredAbility { ability: 0 }
                && item.source.is_some_and(|s| s.id == source)
        })
        .collect()
}

fn drain(g: &mut Game) {
    for _ in 0..20 {
        if g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
            && g.state.ordering_triggers.is_empty()
            && g.state.pending == Pending::Priority
        {
            return;
        }
        g.prepare_triggers();
        choose(g, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("20-action departure resolution boundary");
}

fn change_type(g: &mut Game, id: CardId, kinds: AnimationTypeMode, types: AnimationCreatureTypes) {
    g.change_object_form(
        g.object_ref(id),
        AnimationSpec {
            artifact: false,
            creature_types: types,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        kinds,
    );
}

#[test]
fn a_dying_source_observes_itself_and_each_other_currently_controlled_nontoken_subtype() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SELF_OR_GOBLIN),
        (Card::from_name("Day of Judgment").unwrap(), &SWEEP),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let controlled_creature = put(&mut game, player, "Goblin Boarders", Zone::Battlefield);
    let controlled_kindred = put(&mut game, opponent, "Firdoch Core", Zone::Battlefield);
    let opposed_creature = put(&mut game, player, "Goblin Boarders", Zone::Battlefield);
    game.change_controller(game.object_ref(controlled_kindred), player);
    game.change_controller(game.object_ref(opposed_creature), opponent);
    let kindred = game.object_view(controlled_kindred);
    assert!(!kindred.is_creature() && kindred.has_subtype("Goblin"));
    assert_ne!(kindred.owner, kindred.controller);

    let goblin = game.object_view(controlled_creature).card;
    let groups = [Card::GrizzlyBears, goblin].map(|token| TokenGroupView {
        token,
        amount: 1,
        tapped: false,
    });
    let recipes = groups.map(|group| Some(CopyRecipe::new(group.token)));
    let copies = game.create_copy_groups_inner(player, &groups, &recipes, None);
    assert_eq!(copies.len(), 2);
    assert!(!game.advance_entries());
    let source_token = copies[0];
    let goblin_token = copies[1];
    assert!(game.object_view(source_token.card).is_token());
    assert!(game.object_view(goblin_token.card).is_token());
    assert!(game.object_view(goblin_token.card).has_subtype("Goblin"));
    assert!(!game.object_view(source).has_subtype("Goblin"));
    assert!(!game.object_view(source_token.card).has_subtype("Goblin"));

    let source_refs = [game.object_ref(source), source_token];
    let other_refs = [game.object_ref(controlled_creature), kindred.reference];
    let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, sweep, None);
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);

    for source_ref in source_refs {
        let packets = packets(&game, source_ref.card);
        assert_eq!(packets.len(), 3);
        for reference in [source_ref, other_refs[0], other_refs[1]] {
            assert_eq!(
                packets
                    .iter()
                    .filter(|packet| {
                        packet.controller == player
                            && packet.source.unwrap().object == source_ref
                            && packet.event_object.as_ref().unwrap().object == reference
                    })
                    .count(),
                1,
                "exact departure {reference:?}",
            );
        }
    }
    drain(&mut game);
    assert_eq!(game.state.players[player.index()].life, 26);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

#[test]
fn destroy_exclusions_use_live_types_and_only_spare_the_original_source() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Impact Tremors").unwrap(), &EXCLUSION_SWEEP),
        (
            Card::from_name("Phyrexian Arena").unwrap(),
            &EXCLUSION_OBSERVER,
        ),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let observer = put(&mut game, player, "Phyrexian Arena", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let shielded = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.set_counters(shielded, Counters::of(CounterKind::Shield, 1));
    let artifact_creature = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let elf = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let kindred = put(&mut game, player, "Morcant's Eyes", Zone::Battlefield);
    assert!(!game.object_view(kindred).is_creature());
    assert!(game.object_view(kindred).has_subtype("Elf"));
    let new_artifact = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.change_object_form(
        game.object_ref(new_artifact),
        AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    assert_eq!(game.object_view(new_artifact).kinds & 16, 16);

    let mut returned = game.clone();
    returned.move_object(source, Zone::Exile);
    returned.move_object(source, Zone::Battlefield);
    assert_ne!(returned.object_ref(source), source_ref);
    for (mut branch, source_survives) in [(game, true), (returned, false)] {
        let mut destroyed = vec![branch.object_ref(observer), branch.object_ref(creature)];
        if !source_survives {
            destroyed.push(branch.object_ref(source));
        }
        act(&mut branch, Action::Pass);
        let saved = branch.snapshot();
        let index = branch
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = branch.clone();
        indexed
            .apply_index(opponent, branch.revision(), index)
            .unwrap();
        act(&mut branch, Action::Pass);
        assert_eq!(branch.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);

        let packets = packets(&branch, observer);
        assert_eq!(packets.len(), 1);
        let event = packets[0].event_object.as_ref().unwrap();
        let subjects = event.semantic_objects.as_ref().unwrap();
        for reference in destroyed {
            assert!(
                event.object == reference || subjects.contains(&DamageSourceRef::Object(reference))
            );
            assert_eq!(branch.object_view(reference.card).zone, Zone::Graveyard);
        }
        assert_eq!(branch.on_battlefield(source), source_survives);
        for id in [
            shielded,
            artifact_creature,
            land,
            elf,
            kindred,
            new_artifact,
        ] {
            assert!(branch.on_battlefield(id));
        }
        assert_eq!(branch.counter_count(shielded, CounterKind::Shield), 0);
        drain(&mut branch);
        assert_eq!(branch.state.players[player.index()].life, 21);
    }
}

#[test]
fn controlled_death_batch_includes_artifact_only_and_dual_type_once_with_source_lki() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BATCH_OBSERVER),
        (Card::from_name("Day of Judgment").unwrap(), &SWEEP),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p.other(), "Soul-Guide Lantern", Zone::Battlefield);
    g.state.objects[artifact as usize].controller = p;
    let vehicle = put(&mut g, p, "Clamorous Ironclad", Zone::Battlefield);
    g.change_object_form(
        g.object_ref(vehicle),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    let opponent = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.state.objects[opponent as usize].controller = p.other();
    let old = [artifact, vehicle, source, opponent].map(|id| g.object_ref(id));
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    act(&mut g, Action::Pass);
    let checkpoint = g.snapshot();
    let revision = g.revision();
    let pass = g
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    let mut indexed = g.clone();
    act(&mut g, Action::Pass);
    indexed.apply_index(p.other(), revision, pass).unwrap();
    assert_eq!(g.snapshot(), indexed.snapshot());

    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    let packets = packets(&g, source);
    assert_eq!(packets.len(), 1);
    let event = packets[0].event_object.as_ref().unwrap();
    let mut observed = vec![DamageSourceRef::Object(event.object)];
    observed.extend(
        event
            .semantic_objects
            .iter()
            .flat_map(|rows| rows.iter())
            .copied(),
    );
    let expected = [
        old[0],
        old[1],
        g.object_ref(artifact),
        g.object_ref(vehicle),
    ];
    assert_eq!(observed.len(), expected.len());
    assert!(
        expected
            .into_iter()
            .all(|id| observed.contains(&DamageSourceRef::Object(id)))
    );
    assert!(!observed.contains(&DamageSourceRef::Object(old[2])));
    assert!(!observed.contains(&DamageSourceRef::Object(old[3])));
    drain(&mut g);
    assert_eq!(g.hand_count(p), 1);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p.other(), revision, pass),
        Err(Error::StaleRevision)
    );
}

#[test]
fn death_batch_turn_limit_ignores_self_and_exile_and_resets_next_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BATCH_OBSERVER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, p, "Soul-Guide Lantern", Zone::Battlefield);
    let second = put(&mut g, p, "Soul-Guide Lantern", Zone::Battlefield);
    let third = put(&mut g, p, "Soul-Guide Lantern", Zone::Battlefield);

    let mut exile = g.clone();
    put(&mut exile, p, "Rest in Peace", Zone::Battlefield);
    assert_eq!(
        exile.move_object(first, Zone::Graveyard).destination,
        Zone::Exile
    );
    assert!(packets(&exile, source).is_empty());
    let mut self_only = g.clone();
    self_only.move_object(source, Zone::Graveyard);
    assert!(packets(&self_only, source).is_empty());

    g.move_object(first, Zone::Graveyard);
    drain(&mut g);
    assert_eq!(g.hand_count(p), 1);
    g.move_object(second, Zone::Graveyard);
    assert!(packets(&g, source).is_empty());
    g.state.turn += 1;
    g.state.active = p.other();
    g.begin_turn();
    g.move_object(third, Zone::Graveyard);
    drain(&mut g);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn own_turn_mutant_deaths_use_each_pre_event_power_including_the_observer() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTANT_OBSERVER)]);
    let p = Player::P0;
    for active in [p, p.other()] {
        let mut g = scenario(active);
        let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let stolen = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.objects[stolen as usize].controller = p;
        let negative = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.state.objects[negative as usize].growth.power = -3;
        let enemy = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.state.objects[enemy as usize].controller = p.other();
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        for id in [source, stolen, negative, enemy] {
            change_type(
                &mut g,
                id,
                AnimationTypeMode::PreserveCardTypes,
                AnimationCreatureTypes::Additional(&["Mutant"]),
            );
            assert!(g.object_view(id).has_subtype("Mutant"));
        }
        g.add_counter(source, CounterKind::PlusOne, 1);
        g.add_counter(stolen, CounterKind::PlusOne, 2);
        let expected =
            [source, stolen, negative].map(|id| (g.object_ref(id), g.object_view(id).power));
        let wrath = put(&mut g, active, "Day of Judgment", Zone::Hand);
        cast(&mut g, wrath, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        let packets = packets(&g, source);
        if active != p {
            assert!(packets.is_empty());
            continue;
        }
        assert_eq!(packets.len(), 3);
        for (reference, power) in expected {
            assert!(packets.iter().any(|item| {
                item.event_object.as_ref().is_some_and(|event| {
                    event.object == reference && matches!(
                        event.facts,
                        EventObjectFacts::CreatureComparison(facts) if facts.creature && facts.power == power
                    )
                })
            }));
        }
        g.move_object(stolen, Zone::Exile);
        g.move_object(stolen, Zone::Battlefield);
        drain(&mut g);
        assert_eq!(g.hand_count(p), 7);
    }
}

#[test]
fn graveyard_cast_observers_pay_for_each_exact_incarnation() {
    use rustmage_core::cards::authored::CardExtras;

    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        entry: EntryTapped::Always,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Noncreature,
                    ordinal: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost {
                        colored: [0, 0, 1, 0, 0, 0],
                        generic: 0,
                    })],
                    1,
                ),
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        }],
        ..CardRules::EMPTY
    };
    const EXILE_AS_COST: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[]),
        extras: &CardExtras {
            additional_cost: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &OBSERVER),
        (Card::from_name("Opt").unwrap(), &EXILE_AS_COST),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let battlefield = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);

    let mut opposing_cast = g.clone();
    opposing_cast.state.priority = p.other();
    let spell = put(&mut opposing_cast, p.other(), "Think Twice", Zone::Hand);
    cast(&mut opposing_cast, spell, None);
    assert!(packets(&opposing_cast, first).is_empty());
    assert!(packets(&opposing_cast, second).is_empty());
    assert_eq!(packets(&opposing_cast, enemy).len(), 1);

    let mut creature_cast = g.clone();
    let spell = put(&mut creature_cast, p, "Hill Giant", Zone::Hand);
    cast(&mut creature_cast, spell, None);
    assert!(packets(&creature_cast, first).is_empty());
    assert!(packets(&creature_cast, second).is_empty());

    let mut paid_away = g.clone();
    let spell = put(&mut paid_away, p, "Opt", Zone::Hand);
    act(&mut paid_away, Action::AnnounceCast { card: spell });
    let object = paid_away.object_ref(first);
    act(&mut paid_away, Action::ChooseAdditionalCost { object });
    pay(&mut paid_away);
    assert_eq!(paid_away.object_view(first).zone, Zone::Exile);
    assert!(packets(&paid_away, first).is_empty());
    assert_eq!(packets(&paid_away, second).len(), 1);

    let spell = put(&mut g, p, "Think Twice", Zone::Hand);
    cast(&mut g, spell, None);
    assert!(packets(&g, battlefield).is_empty());
    assert!(packets(&g, enemy).is_empty());
    assert_eq!(packets(&g, first).len(), 1);
    let second_packet = packets(&g, second)[0].id;
    act(&mut g, Action::PutTrigger { id: second_packet });
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.pending, Pending::ResolutionMana { player: p });

    let payment = Action::PayResolutionMana {
        payment: [0, 0, 1, 0, 0, 0],
    };
    let checkpoint = g.snapshot();
    let revision = g.revision();
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &payment)
        .unwrap();
    let mut raw = g.clone();
    let mut indexed = g.clone();
    act(&mut raw, payment.clone());
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(first).zone, Zone::Hand);
    assert_eq!(raw.object_view(second).zone, Zone::Graveyard);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );

    g.move_object(first, Zone::Exile);
    g.move_object(first, Zone::Graveyard);
    act(&mut g, payment);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    let later = put(&mut g, p, "Think Twice", Zone::Hand);
    cast(&mut g, later, None);
    assert_eq!(packets(&g, first).len(), 1);
    assert_eq!(packets(&g, second).len(), 1);
}

#[test]
fn scaled_death_counters_read_each_opposing_creatures_actual_pre_departure_power() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::Opponent,
                ..DepartureRule::CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::DeathEventPower,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let positive = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let negative = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(positive, CounterKind::PlusOne, 2);
    game.state.objects[negative as usize].growth.power = -4;
    game.record_control(game.object_ref(friendly), player, None);
    game.sacrifice_batch(&[
        (player.other(), positive),
        (player.other(), negative),
        (player, friendly),
    ]);
    game.prepare_triggers();
    assert_eq!(packets(&game, source).len(), 2);
    drain(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 5);
}

#[test]
fn opponents_ownership_controls_each_death_trigger_even_when_control_was_swapped() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::on_departure(
            DepartureRule {
                subject: DepartureSubject::OwnedByOpponentOfSourceController,
                ..DepartureRule::DIES
            },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    let observer = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let donated = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), caster, None);
    game.record_control(game.object_ref(donated), opponent, None);
    put(&mut game, caster, "Island", Zone::Library);
    put(&mut game, caster, "Swamp", Zone::Library);
    let objects = [observer, stolen, donated, land].map(|id| game.object_ref(id));
    game.destroy_objects_outcome(objects);
    game.prepare_triggers();
    assert_eq!(packets(&game, observer).len(), 2);
    drain(&mut game);
    assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
    assert_eq!(game.state.players[caster.index()].life, 18);
    assert_eq!(game.state.players[opponent.index()].life, 20);
    assert_eq!(game.hand_count(caster), 2);
}
