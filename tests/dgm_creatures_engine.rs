//! Typed fixtures for entry replacements and creature events.
use crate::{activation, flows, forks::branch, passes, support::*, target_card};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::authored::{CardExtras, CardRules, one},
    cards::*,
    engine::*,
};

const UNLEASH: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Unleash],
    }],
    ..CardRules::EMPTY
};

fn unleash(counter: bool) -> Action {
    Action::ChooseEntryUnleash { counter }
}

fn blockers(g: &mut Game, cards: &[CardId]) {
    flows::advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in cards {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    flows::advance(g, |g| g.state.pending == Pending::Blockers);
}

#[test]
fn unleash_is_optional_on_entry_and_any_plus_one_counter_prevents_declaration() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNLEASH)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let attacker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, card, None);
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::EntryUnleash { player: P });
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    assert_eq!(
        g.legal_actions(),
        [Action::Concede, unleash(true), unleash(false)]
    );
    for player in [P, Q] {
        assert_eq!(
            g.observe(player).entry_unleash.unwrap().entrant,
            Some(g.object_ref(card))
        );
    }
    for answer in [unleash(true), unleash(false)] {
        let encoded = serde_json::to_value(&answer).unwrap();
        assert_eq!(serde_json::from_value::<Action>(encoded).unwrap(), answer);
    }
    reject(&mut g, Action::Pass);
    reject(&mut g, Action::ChooseEntryRiot { counter: true });
    let saved = g.snapshot();
    assert!(g.apply(Q, unleash(true)).is_err());
    assert_eq!(g.snapshot(), saved);
    let mut added = g.clone();
    branch(&mut added, unleash(true));
    assert_eq!(stats(&added, card), (2, 3));
    assert!(added.put_counter_on_source_this_turn(added.object_ref(card), P));
    branch(&mut g, unleash(false));
    assert_eq!(stats(&g, card), (1, 2));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    assert!(!g.keywords(card).contains(Keywords::HASTE));
    for game in [&mut added, &mut g] {
        game.state.active = Q;
        game.state.priority = Q;
        blockers(game, &[attacker]);
    }
    let block = Action::Block {
        blocker: card,
        attacker,
    };
    reject(&mut added, block.clone());
    let reference = added.object_ref(card);
    added.remove_abilities_exact(&[reference], reference, P, AnimationDuration::Permanent);
    branch(&mut added, block.clone());
    g.add_counter(card, CounterKind::PlusOne, 1);
    reject(&mut g, block.clone());
    g.set_counters(card, Counters::default());
    branch(&mut g, block);
    act(&mut g, Action::FinishBlockers);
    g.add_counter(card, CounterKind::PlusOne, 1);
    assert_eq!(g.state.blocks, [(card, attacker)]);
    passes(&mut g);
    assert_eq!(g.object_view(card).damage, 2);
}

#[test]
fn simultaneous_unleash_orders_by_controller_and_preserves_hidden_slots_and_public_answers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNLEASH)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let second = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    let one = g.entry_move(first, Zone::Battlefield, false);
    let two = g.entry_move(second, Zone::Battlefield, false);
    g.stage_entries(vec![two, one], None);
    assert!(g.advance_entries());
    assert_eq!(g.actor(), Some(P));
    assert_eq!(
        g.observe(P).entry_unleash.unwrap().entrant,
        Some(g.object_ref(first))
    );
    assert_eq!(g.observe(Q).entry_unleash.unwrap().entrant, None);
    branch(&mut g, unleash(true));
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    let view = g.observe(Q);
    assert_eq!(
        view.entry_unleash.unwrap().entrant,
        Some(g.object_ref(second))
    );
    assert_eq!(view.entry_unleash_answers.len(), 1);
    assert_eq!(view.entry_unleash_answers[0].entrant, None);
    assert_eq!(view.entry_unleash_answers[0].counter, Some(true));
    branch(&mut g, unleash(false));
    assert_eq!(g.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(second, CounterKind::PlusOne), 0);
    assert!(g.observe(Q).entry_unleash_answers.is_empty());
}

#[test]
fn copied_unleash_obeys_counter_prohibitions_and_normal_replacements() {
    const COPY: CardRules = CardRules {
        effect: Effect::Creature(0, 0),
        extras: &CardExtras {
            entry_copy: Some(EntryCopySpec {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                optional: true,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &UNLEASH), (Card::GoblinPiker, &COPY)]);
    for prohibited in [true, false] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        put(
            &mut g,
            P,
            if prohibited {
                "Solemnity"
            } else {
                "Hardened Scales"
            },
            Zone::Battlefield,
        );
        let copy = put(&mut g, P, "Goblin Piker", Zone::Hand);
        cast(&mut g, copy, None);
        passes(&mut g);
        let object = Some(g.object_ref(source));
        branch(&mut g, Action::ChooseEntryCopy { object });
        if !prohibited {
            assert_eq!(g.observe(P).entry_unleash.unwrap().card, Card::GrizzlyBears);
            branch(&mut g, unleash(true));
        }
        assert_eq!(g.object_view(copy).zone, Zone::Battlefield);
        assert_eq!(
            g.counter_count(copy, CounterKind::PlusOne),
            if prohibited { 0 } else { 2 }
        );
    }
}

const EVOLVE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::EVOLVE,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvolves,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_OTHER_CREATURES,
                predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};

#[test]
fn evolve_rechecks_either_axis_and_uses_departure_stats_of_the_exact_entrant() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EVOLVE)]);
    let mut g = scenario(P);
    let source = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let equal = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, equal, None);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    let entrant = put(&mut g, P, "Aegis Turtle", Zone::Hand);
    cast(&mut g, entrant, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    g.state.objects[entrant as usize].growth.toughness = -3;
    let mut old = g.clone();
    let first = old.object_ref(entrant);
    old.move_object(entrant, Zone::Exile);
    let mut absent = old.clone();
    settle(&mut absent);
    assert_eq!(absent.counter_count(source, CounterKind::PlusOne), 0);

    // Returning as a 0/5 triggers evolve again. Only this new entry qualifies.
    old.move_object(entrant, Zone::Battlefield);
    assert_eq!(stats(&old, entrant), (0, 5));
    old.prepare_triggers();
    assert_eq!(old.state.stack.len(), 2);
    assert_eq!(
        old.state.stack[0].event_object.as_ref().unwrap().object,
        first
    );
    assert_eq!(
        old.state.stack[1].event_object.as_ref().unwrap().object,
        old.object_ref(entrant)
    );
    passes(&mut old);
    assert_eq!(old.counter_count(source, CounterKind::PlusOne), 1);
    settle(&mut old);
    assert_eq!(old.counter_count(source, CounterKind::PlusOne), 1);

    g.state.objects[entrant as usize].growth.power = 3;
    let mut greater = g.clone();
    greater.move_object(entrant, Zone::Exile);
    settle(&mut greater);
    assert_eq!(greater.counter_count(source, CounterKind::PlusOne), 1);
    let mut gone = g.clone();
    gone.move_object(source, Zone::Exile);
    gone.move_object(source, Zone::Battlefield);
    settle(&mut gone);
    assert_eq!(gone.counter_count(source, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
}

#[test]
fn evolve_fires_once_for_successful_placement_and_checks_recipients_on_resolution() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EVOLVE)]);
    let mut g = scenario(P);
    let source = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(enemy, CounterKind::PlusOne, 1);
    let large = put(&mut g, P, "Hill Giant", Zone::Hand);
    cast(&mut g, large, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);

    let mut stopped = g.clone();
    put(&mut stopped, Q, "Solemnity", Zone::Battlefield);
    passes(&mut stopped);
    assert!(stopped.state.stack.is_empty());
    assert_eq!(stopped.counter_count(source, CounterKind::PlusOne), 0);

    let mut ordinary = g.clone();
    ordinary.add_counter(source, CounterKind::PlusOne, 1);
    passes(&mut ordinary);
    assert!(ordinary.state.stack.is_empty());
    assert_eq!(ordinary.counter_count(source, CounterKind::PlusOne), 1);

    let doubler = put(&mut g, P, "Doubling Season", Zone::Battlefield);
    passes(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(doubler, Zone::Graveyard);
    g.add_counter(friend, CounterKind::PlusOne, 1);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(friend, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(large, CounterKind::PlusOne), 0);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 1);
}

#[test]
fn simultaneous_entrants_include_entry_counters_and_only_the_first_trigger_can_grow_the_source() {
    const BASIC: CardRules = CardRules {
        triggers: &[TriggeredAbility::EVOLVE],
        ..EVOLVE
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BASIC)]);
    let mut g = scenario(Q);
    let source = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    let equal = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let large = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    let opponent = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let mut moves =
        [source, equal, large, opponent].map(|id| g.entry_move(id, Zone::Battlefield, false));
    moves[1].effect_counter = Some((CounterKind::PlusOne, 1));
    g.stage_entries(Vec::from(moves), None);
    assert!(!g.advance_entries());
    g.prepare_triggers();
    assert!(matches!(
        g.state.pending,
        Pending::OrderTriggers { player: Q }
    ));
    choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
}

#[test]
fn plus_one_damage_triggers_draw_separately_and_keep_qualification_from_the_hit() {
    const DRAW: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::PlusOne,
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::may(1), Instruction::draw(1)],
        )],
        ..CardRules::EMPTY
    };
    let anthem = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(anthem, &DRAW)]);
    let mut g = scenario(P);
    spawn(&mut g, P, anthem, Zone::Battlefield);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    g.add_counter(a, CounterKind::PlusOne, 2);
    g.add_counter(b, CounterKind::PlusOne, 1);
    blockers(&mut g, &[a, b, c]);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert!(matches!(
        g.state.pending,
        Pending::OrderTriggers { player: P }
    ));
    choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
    assert_eq!(g.state.stack.len(), 2);
    for id in [a, b] {
        g.set_counters(id, Counters::default());
    }
    for accept in [false, true] {
        passes(&mut g);
        branch(&mut g, Action::ChooseOptional { accept });
    }
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
}

const SHIELD: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventDamageToControlledCreatureTokens,
        )],
    }],
    ..CardRules::EMPTY
};

fn hit(g: &Game, source: CardId, recipient: CardId) -> DamageEvent {
    DamageEvent {
        source: g.damage_source(source),
        target: Target::Card(recipient),
        amount: 1,
        combat: false,
        preventable: true,
    }
}

#[test]
fn creature_tokens_use_current_control_and_prevention_applies_to_the_entire_simultaneous_batch() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SHIELD)]);
    let mut g = scenario(P);
    let shield = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let friend = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let [ours, theirs] = [P, Q].map(|player| {
        let token = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        g.state.objects[token as usize].copy_kind = CopyKind::Token;
        token
    });
    let mut swapped = g.clone();
    swapped.change_controller(swapped.object_ref(shield), Q);
    swapped.apply_damage_batch(&[hit(&swapped, enemy, ours), hit(&swapped, friend, theirs)]);
    swapped.advance_replacements(true);
    assert_eq!(swapped.object_view(ours).damage, 1);
    assert_eq!(swapped.object_view(theirs).damage, 0);
    let mut cannot_prevent = g.clone();
    cannot_prevent.apply_damage_batch(&[DamageEvent {
        preventable: false,
        ..hit(&cannot_prevent, enemy, ours)
    }]);
    cannot_prevent.advance_replacements(true);
    assert_eq!(cannot_prevent.object_view(ours).damage, 1);

    g.apply_damage_batch(&[
        DamageEvent {
            amount: 7,
            ..hit(&g, enemy, shield)
        },
        hit(&g, enemy, ours),
        DamageEvent {
            combat: true,
            ..hit(&g, enemy, ours)
        },
        hit(&g, enemy, friend),
        hit(&g, friend, theirs),
    ]);
    g.advance_replacements(true);
    assert_eq!(g.object_view(ours).damage, 0);
    assert_eq!(g.object_view(theirs).damage, 1);
    assert_eq!(g.object_view(friend).damage, 1);
    assert!(g.object_view(shield).damage >= 7 || g.object_view(shield).zone == Zone::Graveyard);
}

#[test]
fn token_controller_orders_damage_doubling_and_prevention() {
    const DOUBLE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::DoubleDamage,
            )],
        }],
        ..CardRules::EMPTY
    };
    let enchantment = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SHIELD), (enchantment, &DOUBLE)]);
    let mut g = scenario(P);
    let shield = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let doubler = spawn(&mut g, P, enchantment, Zone::Battlefield);
    let dealer = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.create_tokens(Q, Card::from_catalogue_id(5329), 1, false);
    let token = g.controlled_token_ids(Q).next().unwrap();
    g.apply_damage_batch(&[hit(&g, dealer, token)]);
    g.advance_replacements(true);
    assert_eq!(g.actor(), Some(Q));
    for card in [shield, doubler] {
        let mut copy = g.clone();
        let choice = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::ChooseReplacement { source, .. } if source.card == card))
            .unwrap();
        branch(&mut copy, choice);
        assert_eq!(copy.object_view(token).damage, 0);
        assert_eq!(copy.object_view(token).zone, Zone::Battlefield);
    }
}

const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFrom(
            ProtectionQuality::Creatures,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn protection_sees_friendly_and_enemy_creatures_including_hand_and_graveyard_abilities() {
    const AIM: ActivatedAbility = ActivatedAbility::battlefield(
        ActivationCost::ZERO,
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 1, 1)],
    );
    const SOURCES: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        activated: &[
            AIM,
            ActivatedAbility {
                origin: ActivationOrigin::Hand,
                ..AIM
            },
            ActivatedAbility {
                origin: ActivationOrigin::Graveyard,
                ..AIM
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (Card::GoblinPiker, &SOURCES),
    ]);
    for player in [P, Q] {
        let mut g = scenario(player);
        let protected = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        for (index, zone) in [
            (0, Zone::Battlefield),
            (1, Zone::Hand),
            (2, Zone::Graveyard),
        ] {
            let source = put(&mut g, player, "Goblin Piker", zone);
            let mut trial = g.clone();
            branch(&mut trial, activation(source, index));
            reject(&mut trial, target_card(protected));
            branch(&mut trial, target_card(other));
        }
        let spell = put(&mut g, player, "Giant Growth", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(protected)));
        settle(&mut g);
        assert_eq!(stats(&g, protected), (7, 7));
    }
}

#[test]
fn protection_uses_last_known_damage_source_and_forbids_all_creature_blockers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let mut g = scenario(P);
    let protected = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let friendly = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let human = put(&mut g, Q, "Youthful Knight", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let saved = hit(&g, friendly, protected);
    g.move_object(friendly, Zone::Graveyard);
    g.apply_damage_batch(&[saved, hit(&g, human, protected)]);
    assert_eq!(g.object_view(protected).damage, 0);
    g.apply_damage_batch(&[DamageEvent {
        preventable: false,
        ..saved
    }]);
    assert_eq!(g.object_view(protected).damage, 1);
    blockers(&mut g, &[protected]);
    for blocker in [human, other] {
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: protected,
            },
        );
    }
    branch(&mut g, Action::FinishBlockers);
}

#[test]
fn protection_checks_creature_status_before_and_after_reconfiguration() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let mut g = scenario(P);
    let protected = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let ordinary = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let gear = put(&mut g, P, "Cloudsteel Kirin", Zone::Battlefield);
    let source = g.object_ref(gear);
    let bearer = g.object_ref(protected);
    assert!(!g.equipment_can_attach(source, bearer));
    branch(&mut g, activation(gear, 0));
    reject(&mut g, target_card(protected));
    branch(&mut g, target_card(ordinary));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    crate::pay_if_pending(&mut g);
    settle(&mut g);
    assert!(!g.object_view(gear).is_creature());
    assert!(g.equipment_can_attach(source, bearer));
    branch(&mut g, activation(gear, 0));
    branch(&mut g, target_card(protected));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    crate::pay_if_pending(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(gear).attached_to, Some(bearer));
}
