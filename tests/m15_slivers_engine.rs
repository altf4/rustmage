//! Controlled creatures of a subtype as targets and recipients of entry abilities.
//! Goblins provide both creature and noncreature Kindred fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledCreatureOfSubtype("Goblin"),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::RelatedAbilityController,
        )],
    )],
    ..CardRules::EMPTY
};

const TWO_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::PERMANENT); 2]),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposing_target_acquisitions_count_distinct_matching_creatures_for_each_observer() {
    let observer = Card::from_name("Goblin Piker").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &TAX), (spell, &TWO_TARGETS)]);
    let p = Player::P0;
    let q = p.other();
    for (caster, distinct, second_name, expected) in [
        (q, true, "Universal Automaton", 4),
        (q, true, "Boggart Mischief", 2),
        (q, true, "Hill Giant", 2),
        (q, false, "Goblin Assailant", 2),
        (p, true, "Goblin Assailant", 0),
    ] {
        let mut g = scenario(caster);
        let first = spawn(&mut g, p, observer, Zone::Battlefield);
        spawn(&mut g, p, observer, Zone::Battlefield);
        let second = if distinct {
            put(&mut g, p, second_name, Zone::Battlefield)
        } else {
            first
        };
        let card = spawn(&mut g, caster, spell, Zone::Hand);
        announce(&mut g, card, &[Target::Card(first), Target::Card(second)]);
        order(&mut g);
        assert_eq!(g.state.stack.len(), expected + 1);
        let original = g.state.stack[0].id;
        assert!(
            g.state.stack.iter().skip(1).all(
                |packet| packet.related_stack.unwrap().id == original && packet.controller == p
            )
        );
        if expected > 0 {
            g.move_object(first, Zone::Exile);
        }
        for _ in 0..expected {
            pass_pair(&mut g);
            assert_eq!(g.actor(), Some(caster));
            reject(
                &mut g,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 1],
                },
            );
            choose(&mut g, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        }
        settle(&mut g);
        let all_targets_gone = expected > 0 && !distinct;
        assert_eq!(
            g.state.players[caster.index()].life,
            if all_targets_gone { 20 } else { 21 }
        );
    }
}

#[test]
fn subtype_target_observer_counters_an_ability_and_charges_its_current_controller() {
    let observer = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &TAX)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(q);
    let source = spawn(&mut g, p, observer, Zone::Battlefield);
    let recipient = put(&mut g, p, "Goblin Assailant", Zone::Battlefield);
    let pinger = put(&mut g, q, "Prodigal Pyromancer", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: pinger,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(
        g.state.stack[1].related_stack.unwrap().id,
        g.state.stack[0].id
    );
    g.move_object(source, Zone::Graveyard);
    let mut changed = g.clone();
    changed.state.stack[0].controller = p;
    pass_pair(&mut changed);
    assert_eq!(changed.actor(), Some(p));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(q));
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(recipient).damage, 0);
}

#[test]
fn copied_spells_trigger_only_on_final_target_bindings_and_keep_their_own_stack_link() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let observer = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &TAX), (Card::Shock, &COPY)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(q);
    let recipient = spawn(&mut g, p, observer, Zone::Battlefield);
    let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, q, "Giant Growth", Zone::Hand);
    let copier = spawn(&mut g, q, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(other)));
    cast(&mut g, copier, Some(Target::Spell(spell)));
    pass_pair(&mut g);
    let before = g.snapshot();
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(recipient),
        },
    );
    assert!(g.state.pending_triggers.is_empty());
    let mut final_target = g.clone();
    act(&mut final_target, Action::FinishStackTargets);
    assert_eq!(final_target.state.stack.len(), 3);
    assert_eq!(
        final_target.state.stack[2].related_stack.unwrap().id,
        final_target.state.stack[1].id
    );
    pass_pair(&mut final_target);
    act(&mut final_target, Action::DeclineResolutionMana);
    settle(&mut final_target);
    assert_eq!(stats(&final_target, recipient), (2, 2));
    assert_eq!(stats(&final_target, other), (6, 6));
    g.restore(&before).unwrap();
    act(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(stats(&g, other), (9, 9));
}

const ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger {
                subtype: "Goblin",
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfEnters),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
        program: &[
            Instruction::may(1),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    ..CardRules::EMPTY
};

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn recipient_owns_entry_target_and_exile_duration_even_after_provider_departure() {
    let provider = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ENTRY)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let giver = spawn(&mut g, p, provider, Zone::Battlefield);
        let entrant = put(&mut g, p, "Universal Automaton", Zone::Hand);
        let protected = put(&mut g, q, "Cerulean Drake", Zone::Battlefield);
        let fallback = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        cast(&mut g, entrant, None);
        pass_pair(&mut g);
        reject(&mut g, target(giver));
        // The red provider cannot target the Drake. The colorless recipient can.
        act(&mut g, target(protected));
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        let packet = g.state.stack.last().unwrap();
        assert_eq!(packet.source.unwrap().object, g.object_ref(entrant));
        let grant = packet.attachment_trigger.as_ref().unwrap();
        assert_eq!(grant.grantor, g.object_ref(giver));
        assert_eq!(grant.recipient, g.object_ref(entrant));
        let mut gone = g.clone();
        gone.move_object(entrant, Zone::Exile);
        pass_pair(&mut gone);
        // The delayed duration has already ended. CR 608.2d leaves no
        // legal way to accept this optional exile.
        assert_eq!(gone.state.pending, Pending::Priority);
        reject(&mut gone, Action::ChooseOptional { accept: true });
        settle(&mut gone);
        assert!(gone.on_battlefield(protected));
        g.move_object(giver, Zone::Exile);
        pass_pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert!(decline.on_battlefield(protected));
        let original = g.object_ref(protected);
        act(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(g.object_view(protected).zone, Zone::Exile);
        assert!(g.on_battlefield(fallback));
        let murder = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, murder, Some(Target::Card(entrant)));
        settle(&mut g);
        assert_eq!(g.object_view(protected).zone, Zone::Battlefield);
        assert_eq!(g.object_view(protected).controller, q);
        assert_ne!(g.object_ref(protected), original);
    }
}

#[test]
fn subtype_entry_grants_apply_to_simultaneous_entrants_including_each_provider() {
    let provider = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ENTRY)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let first = spawn(&mut g, p, provider, Zone::Hand);
    let second = spawn(&mut g, p, provider, Zone::Hand);
    let ally = put(&mut g, p, "Goblin Assailant", Zone::Hand);
    let other = put(&mut g, q, "Goblin Assailant", Zone::Hand);
    let unrelated = put(&mut g, p, "Hill Giant", Zone::Hand);
    for (permanent, expected) in [
        (None, 6),
        (Some("Torpor Orb"), 0),
        (Some("Panharmonicon"), 12),
    ] {
        let mut branch = g.clone();
        if let Some(name) = permanent {
            put(&mut branch, p, name, Zone::Battlefield);
        }
        let moves = [first, second, ally, other, unrelated]
            .map(|id| branch.entry_move(id, Zone::Battlefield, false));
        branch.stage_entries(moves.into(), None);
        branch.advance_entries();
        while matches!(branch.state.pending, Pending::EntryTimestamp { .. }) {
            choose(&mut branch, |action| {
                matches!(action, Action::ChooseEntryTimestamp { .. })
            });
        }
        branch.expand_trigger_multiplicity();
        let packets: Vec<_> = branch
            .state
            .stack
            .iter()
            .chain(&branch.state.pending_triggers)
            .chain(&branch.state.ordering_triggers)
            .collect();
        assert_eq!(packets.len(), expected);
        for recipient in [first, second, ally] {
            for provider in [first, second] {
                let count = packets
                    .iter()
                    .filter(|packet| {
                        packet.source.unwrap().object == branch.object_ref(recipient)
                            && packet.attachment_trigger.as_ref().unwrap().grantor
                                == branch.object_ref(provider)
                    })
                    .count();
                assert_eq!(count, expected / 6);
            }
        }
    }
    let provider = spawn(&mut g, p, provider, Zone::Battlefield);
    let source = g.object_ref(provider);
    g.remove_abilities_exact(&[source], source, p, AnimationDuration::Permanent);
    cast(&mut g, ally, None);
    settle(&mut g);
    assert!(g.on_battlefield(ally));
}

#[test]
fn subtype_grants_charge_one_scan_plus_the_actual_grant_instances() {
    // Non-Goblin providers let the army size and number of emitted grants vary independently.
    let provider = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(provider, &ENTRY)]);
    let p = Player::P0;
    for n in [40, 171] {
        for (providers, recipients) in [(1, n), (n, 1), (n, n)] {
            let mut g = scenario(p);
            for _ in 0..providers {
                spawn(&mut g, p, provider, Zone::Battlefield);
            }
            let ids: Vec<_> = (0..n)
                .map(|i| {
                    put(
                        &mut g,
                        p,
                        if i < recipients {
                            "Goblin Assailant"
                        } else {
                            "Bear Cub"
                        },
                        Zone::Battlefield,
                    )
                })
                .collect();
            let budget = 200 * g.state.objects.len() + 20 * providers * recipients;
            for attacking in [false, true] {
                if attacking {
                    for &card in &ids {
                        g.state.attackers.push(Attacker {
                            card,
                            defender: Some(CombatDefender::Player(p.other())),
                            blocked: false,
                        });
                    }
                }
                Game::limit_next_legality_check(budget);
                let result = g
                    .check_work(|| ability_evaluation::evaluate_abilities(&g))
                    .expect("bounded static layer");
                Game::limit_next_legality_check(budget);
                g.check_work(|| {
                    let query = g.characteristic_query();
                    for (i, &id) in ids.iter().enumerate() {
                        let count = if i < recipients { providers } else { 0 };
                        assert_eq!(result.result.objects[id as usize].grants.len(), count);
                        assert_eq!(query.ability_availability(id).unwrap().grants.len(), count);
                    }
                })
                .expect("bounded standalone query");
            }
        }
    }
}

#[test]
fn subtype_entry_dispatch_charges_each_frozen_grant_once() {
    let provider = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(provider, &ENTRY)]);
    let p = Player::P0;
    for n in [40, 171] {
        for (providers, recipients) in [(1, n), (n, 1), (n, n)] {
            let mut g = scenario(p);
            for _ in 0..providers {
                spawn(&mut g, p, provider, Zone::Battlefield);
            }
            let ids: Vec<_> = (0..recipients)
                .map(|_| put(&mut g, p, "Goblin Assailant", Zone::Hand))
                .collect();
            let events = g.move_objects_raw(&ids, Zone::Battlefield);
            let rules = g.entry_trigger_rules(&events);
            let query = g.characteristic_query();
            let views: Vec<_> = events
                .iter()
                .map(|event| query.object_view(event.after.card))
                .collect();

            // Layer evaluation is metered separately. Here the frozen object
            // views already contain one grant per provider. Dispatch must
            // pay for each emitted packet without searching the same view again.
            let mut branch = g.clone();
            let emitted = providers * recipients;
            Game::limit_next_legality_check(64 * (providers + recipients + emitted));
            g.check_work(|| {
                for (source, event) in views.iter().zip(&events) {
                    branch.granted_creature_zone_triggers(source, event, Some(&rules));
                }
            })
            .unwrap_or_else(|| {
                panic!("repeated scans dispatching {providers} grants to {recipients} entrants")
            });
            assert_eq!(branch.state.pending_triggers.len(), emitted);
            for (source, batch) in views
                .iter()
                .zip(branch.state.pending_triggers.chunks_exact(providers))
            {
                let grants = &source.abilities.as_ref().unwrap().grants;
                assert_eq!(grants.len(), providers);
                for (grant, packet) in grants.iter().zip(batch) {
                    assert_eq!(packet.entering_object, Some(source.reference));
                    assert_eq!(
                        packet.attachment_trigger.as_ref().unwrap().grantor,
                        grant.grantor
                    );
                }
            }
            // Independent callers still have to prove grant membership.
            let mut stale = branch.state.pending_triggers[0]
                .attachment_trigger
                .clone()
                .unwrap();
            // An indexed check must not accept the right grant at the wrong slot.
            assert!(!branch.queue_zone_trigger_with_entry_counts(
                &views[0],
                0,
                &events[0],
                Some(stale.clone()),
                Some(1),
                None,
            ));
            stale.grantor.generation += 1;
            assert!(!branch.queue_zone_trigger_from(&views[0], 0, &events[0], Some(stale)));
            assert_eq!(branch.state.pending_triggers.len(), emitted);
        }
    }
}

#[test]
fn copied_entry_grant_origins_are_indexed_once_for_the_batch() {
    let provider = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(provider, &ENTRY)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let printed = spawn(&mut g, p, provider, Zone::Battlefield);
    for _ in 0..40 {
        spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    }
    g.copy_to_controlled_subtype(
        p,
        "Bear",
        CopyRecipe::new(provider),
        CopyDeadline::EndOfTurn,
    );
    let ids = [(); 4].map(|_| put(&mut g, p, "Goblin Assailant", Zone::Hand));
    let events = g.move_objects_raw(&ids, Zone::Battlefield);
    let rules = g.entry_trigger_rules(&events);
    let query = g.characteristic_query();
    let views = ids.map(|id| query.object_view(id));
    let mut branch = g.clone();
    let expected = 41 * events.len();
    Game::limit_next_legality_check(32 * expected);
    g.check_work(|| {
        for (source, event) in views.iter().zip(&events) {
            branch.granted_creature_zone_triggers(source, event, Some(&rules));
        }
    })
    .expect("each grant must not rescan the copied ability origins");
    assert_eq!(branch.state.pending_triggers.len(), expected);
    for packet in &branch.state.pending_triggers {
        let grant = packet.attachment_trigger.as_ref().unwrap();
        assert_eq!(grant.origin.is_none(), grant.grantor.card == printed);
        assert_eq!(grant.origin, g.copied_grant_origin(grant.grantor));
        assert_eq!(packet.source_ability_origin, grant.origin);
    }
}
