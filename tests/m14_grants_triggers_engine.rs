//! Recipient-owned attack and target triggers granted by static abilities.
use crate::{forks::branch, passes, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const ATTACK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureSubtypeAttackTrigger {
                subtype: "Goblin",
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};

const TARGETED: TriggerCondition = TriggerCondition::SelfTargeted {
    relation: CastRelation::Any,
    spells_only: false,
};
const OPPOSING: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::OpposingCreatureSubtype("Illusion"),
            StaticAbilityFragment::OpposingCreatureTargetTrigger { ability: 0 },
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TARGETED),
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};

fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn opposing_creatures_keep_original_types_and_sacrifice_once_per_provider_per_binding() {
    const PAIR: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[TargetSpec::one(TargetRule::PERMANENT); 2]),
            &[Instruction::gain_life(1)],
        ),
        ..CardRules::EMPTY
    };
    let giver = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(giver, &OPPOSING), (Card::Divination, &PAIR)]);
    let p = Player::P0;
    let q = p.other();
    for actor in [p, q] {
        let mut g = scenario(actor);
        let first = spawn(&mut g, p, giver, Zone::Battlefield);
        let second = spawn(&mut g, p, giver, Zone::Battlefield);
        let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let kindred = put(&mut g, q, "Boggart Mischief", Zone::Battlefield);
        let creature = put(&mut g, q, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let spell = spawn(&mut g, actor, Card::Divination, Zone::Hand);
        assert!(g.has_subtype(creature, "Illusion") && g.has_subtype(creature, "Bear"));
        assert!(!g.has_subtype(kindred, "Illusion") && !g.has_subtype(ally, "Illusion"));
        let mut safe = g.clone();
        announce(
            &mut safe,
            spell,
            &[Target::Card(ally), Target::Card(kindred)],
        );
        assert_eq!(safe.state.stack.len(), 1);
        let mut both = g.clone();
        announce(
            &mut both,
            spell,
            &[Target::Card(creature), Target::Card(other)],
        );
        order(&mut both);
        assert_eq!(both.state.stack.len(), 5);
        settle(&mut both);
        for id in [creature, other] {
            assert_eq!(both.object_view(id).zone, Zone::Graveyard);
        }
        announce(&mut g, spell, &[Target::Card(creature); 2]);
        order(&mut g);
        assert_eq!(g.state.stack.len(), 3);
        for provider in [first, second] {
            let item = g
                .state
                .stack
                .iter()
                .skip(1)
                .find(|packet| {
                    packet.attachment_trigger.as_ref().unwrap().grantor == g.object_ref(provider)
                })
                .unwrap();
            assert_eq!(item.source.unwrap().object, g.object_ref(creature));
            assert_eq!(item.controller, q);
            let grant = item.attachment_trigger.as_ref().unwrap();
            assert_eq!(grant.recipient, g.object_ref(creature));
            let origin = grant.static_origin.unwrap();
            assert_eq!(
                (origin.provider, origin.line, origin.fragment),
                (g.object_ref(provider), 0, 1)
            );
        }
        let mut changed = g.clone();
        changed.change_controller(changed.object_ref(creature), p);
        assert!(!changed.has_subtype(creature, "Illusion"));
        settle(&mut changed);
        assert!(changed.on_battlefield(creature));
        let mut blink = g.clone();
        blink.move_object(creature, Zone::Exile);
        blink.move_object(creature, Zone::Battlefield);
        assert_ne!(blink.object_ref(creature), g.object_ref(creature));
        settle(&mut blink);
        assert!(blink.on_battlefield(creature));
        g.move_object(first, Zone::Exile);
        g.move_object(second, Zone::Exile);
        assert!(!g.has_subtype(creature, "Illusion"));
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(g.state.players[actor.index()].life, 20);
    }
}

#[test]
fn type_layer_grant_survives_provider_blanking_but_later_recipient_blanking_removes_it() {
    let giver = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(giver, &OPPOSING)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(q);
    let source = spawn(&mut g, p, giver, Zone::Battlefield);
    let bear = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, q, "Giant Growth", Zone::Hand);
    let mut changed = g.clone();
    changed.change_controller(changed.object_ref(source), q);
    assert!(!changed.has_subtype(bear, "Illusion"));
    cast(&mut changed, spell, Some(Target::Card(bear)));
    assert_eq!(changed.state.stack.len(), 1);
    for (blank, expected) in [(source, 2), (bear, 1)] {
        let mut child = g.clone();
        let object = child.object_ref(blank);
        child.remove_abilities_exact(&[object], object, p, AnimationDuration::Permanent);
        assert!(child.has_subtype(bear, "Illusion"));
        cast(&mut child, spell, Some(Target::Card(bear)));
        assert_eq!(child.state.stack.len(), expected);
        settle(&mut child);
        assert_eq!(child.on_battlefield(bear), blank == bear);
    }
}

#[test]
fn self_target_grant_observes_activation_alongside_the_auras_own_trigger() {
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
        aura: Some(AuraSpec::CREATURE),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::AttachedCreatureTargeted { spells_only: false },
            &[Instruction::SacrificeSource],
        )],
        ..CardRules::EMPTY
    };
    let giver = Card::from_name("Glorious Anthem").unwrap();
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(giver, &OPPOSING), (aura, &AURA)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(q);
    let host = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let attached = spawn(&mut g, q, aura, Zone::Battlefield);
    g.state.objects[attached as usize].attached_to = Some(g.object_ref(host));
    spawn(&mut g, p, giver, Zone::Battlefield);
    let source = put(&mut g, q, "Icy Manipulator", Zone::Battlefield);
    let mut nontarget = g.clone();
    nontarget.tap_objects_as(p, &[host]);
    assert!(nontarget.state.pending_triggers.is_empty());
    branch(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    for id in [host, attached] {
        assert!(
            g.state
                .stack
                .iter()
                .skip(1)
                .any(|item| item.source.unwrap().object == g.object_ref(id))
        );
    }
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    assert_eq!(g.object_view(attached).zone, Zone::Graveyard);
}

#[test]
fn copy_and_retarget_trigger_only_on_the_final_new_illusion() {
    const REDIRECT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::ChangeTargetSpellTargets],
        ),
        ..CardRules::EMPTY
    };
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
    let giver = Card::from_name("Glorious Anthem").unwrap();
    for (rules, copy) in [(&REDIRECT, false), (&COPY, true)] {
        let _rules = fixture_rules::activate(&[(giver, &OPPOSING), (Card::Shock, rules)]);
        let p = Player::P0;
        let q = p.other();
        let mut g = scenario(p);
        spawn(&mut g, p, giver, Zone::Battlefield);
        let original = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let first = put(&mut g, q, "Bear Cub", Zone::Battlefield);
        let last = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
        let edit = spawn(&mut g, q, Card::Shock, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(original)));
        act(&mut g, Action::Pass);
        cast(&mut g, edit, Some(Target::Spell(spell)));
        passes(&mut g);
        let mut unchanged = g.clone();
        branch(&mut unchanged, Action::FinishStackTargets);
        assert_eq!(unchanged.state.stack.len(), 1 + usize::from(copy));
        reject(
            &mut g,
            Action::SetStackTarget {
                index: 1,
                target: Target::Card(first),
            },
        );
        for id in [first, last] {
            branch(
                &mut g,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Card(id),
                },
            );
            assert!(g.state.pending_triggers.is_empty());
        }
        branch(&mut g, Action::FinishStackTargets);
        assert_eq!(g.state.stack.len(), 2 + usize::from(copy));
        let trigger = g.state.stack.last().unwrap();
        assert_eq!(trigger.controller, q);
        assert_eq!(trigger.source.unwrap().object, g.object_ref(last));
        settle(&mut g);
        assert!(g.on_battlefield(first));
        assert_eq!(g.object_view(last).zone, Zone::Graveyard);
        assert_eq!(stats(&g, original), if copy { (5, 5) } else { (2, 2) });
    }
}

#[test]
fn copied_target_batches_share_discovery_and_keep_each_opposing_grant_distinct() {
    const WIDE: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::up_to(usize::MAX, TargetRule::PERMANENT), &[]),
        ..CardRules::EMPTY
    };
    let giver = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(giver, &OPPOSING), (Card::Divination, &WIDE)]);
    let p = Player::P0;
    let q = p.other();
    for width in [1, 40, 171] {
        for (providers, recipients) in [(1, width), (width, 1), (width, width)] {
            let mut g = scenario(q);
            let spell = spawn(&mut g, q, Card::Divination, Zone::Hand);
            announce(&mut g, spell, &[]);
            let mut copy = g.allocate_spell_copy(&g.state.stack[0].clone(), q);
            let sources: Vec<_> = (0..providers)
                .map(|_| spawn(&mut g, p, giver, Zone::Battlefield))
                .collect();
            let targets: Vec<_> = (0..width)
                .map(|i| {
                    let card = put(
                        &mut g,
                        q,
                        if i < recipients {
                            "Bear Cub"
                        } else {
                            "Boggart Mischief"
                        },
                        Zone::Battlefield,
                    );
                    copy.targets.push(g.bind_target(Target::Card(card)));
                    card
                })
                .collect();
            let emitted = providers * recipients;
            let size = g.state.objects.len();
            for attacking in [false, true] {
                if attacking {
                    g.state
                        .attackers
                        .extend(targets.iter().take(recipients).map(|&card| Attacker {
                            card,
                            defender: Some(CombatDefender::Player(p)),
                            blocked: false,
                        }));
                }
                let layers_budget = 240 * size + 20 * emitted;
                Game::take_creature_grant_rows();
                Game::limit_next_legality_check(layers_budget);
                g.check_work(|| {
                    let layers = ability_evaluation::evaluate_abilities(&g);
                    for (i, &target) in targets.iter().enumerate() {
                        let expected = if i < recipients { providers } else { 0 };
                        assert_eq!(
                            layers.result.objects[target as usize].grants.len(),
                            expected
                        );
                    }
                })
                .expect("one layer-six scan per seat");
                assert_eq!(Game::take_creature_grant_rows(), (size, emitted));
                Game::limit_next_legality_check(layers_budget);
                g.check_work(|| {
                    let query = g.characteristic_query();
                    for (i, &target) in targets.iter().enumerate() {
                        let expected = if i < recipients { providers } else { 0 };
                        assert_eq!(
                            query.ability_availability(target).unwrap().grants.len(),
                            expected
                        );
                    }
                })
                .expect("independent layer query shares the same cohort");
                assert_eq!(Game::take_creature_grant_rows(), (size, emitted));

                let mut child = g.clone();
                let before = ability_evaluation::EVALUATION_COUNT.get();
                Game::take_relation_reads();
                Game::take_creature_subtype_provider_rows();
                Game::take_type_reads();
                Game::limit_next_legality_check(500 * size + 64 * emitted);
                g.check_work(|| child.push_targeted_stack_copy(copy.clone()))
                    .unwrap_or_else(||panic!("target grants repeated at {width}, {providers} providers, {recipients} recipients, attacking {attacking}"));
                assert_eq!(ability_evaluation::EVALUATION_COUNT.get() - before, 1);
                assert_eq!(Game::take_creature_grant_rows(), (size, emitted));
                // There are no animations or type replacements in this
                // batch. A single pass indexes all provider timestamps.
                assert_eq!(Game::take_type_reads(), providers);
                let subtype_visits = Game::take_creature_subtype_provider_rows();
                assert!(
                    subtype_visits >= emitted && subtype_visits <= 4 * emitted,
                    "{subtype_visits} type visits for {emitted} grants"
                );
                let reads = Game::take_relation_reads();
                assert!(
                    reads <= 20 * size + 4 * emitted,
                    "{reads} relations for {emitted} grants"
                );
                assert_eq!(child.state.pending_triggers.len(), emitted);
                for (&id, batch) in targets
                    .iter()
                    .zip(child.state.pending_triggers.chunks_exact(providers))
                {
                    for (&provider, item) in sources.iter().zip(batch) {
                        let grant = item.attachment_trigger.as_ref().unwrap();
                        assert_eq!(grant.grantor, g.object_ref(provider));
                        assert_eq!(grant.recipient, g.object_ref(id));
                        assert_eq!(item.source.unwrap().object, g.object_ref(id));
                        assert_eq!(item.controller, q);
                    }
                }
            }
        }
    }
}

fn declare(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    branch(g, Action::FinishAttackers);
}

fn aim_all(g: &mut Game, actor: Player, target: Target) {
    for _ in 0..24 {
        if g.state.pending == Pending::Priority {
            return;
        }
        assert_eq!(g.actor(), Some(actor));
        assert!(g.observe(actor.other()).actions.is_empty());
        let next = g
            .legal_actions()
            .into_iter()
            .find(|a| {
                matches!(a, Action::PutTrigger { .. } | Action::FinishTargets)
                    || *a == Action::ChooseTarget { target }
            })
            .expect("order or target the next granted trigger");
        branch(g, next);
    }
    panic!("trigger ordering did not finish");
}

#[test]
fn each_attacking_recipient_owns_each_grant_and_keeps_its_own_damage_source() {
    const LINKED: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::LIFELINK,
        ..CardRules::EMPTY
    };
    let giver = Card::from_name("Goblin Piker").unwrap();
    let linked = Card::from_name("Goblin Assailant").unwrap();
    let _rules = fixture_rules::activate(&[(giver, &ATTACK), (linked, &LINKED)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let first = spawn(&mut g, p, giver, Zone::Battlefield);
        let second = spawn(&mut g, p, giver, Zone::Battlefield);
        let ally = spawn(&mut g, p, linked, Zone::Battlefield);
        let unrelated = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let kindred = put(&mut g, p, "Boggart Mischief", Zone::Battlefield);
        let enemy = spawn(&mut g, q, linked, Zone::Battlefield);
        let query = g.characteristic_query();
        for id in [kindred, unrelated, enemy] {
            assert!(query.ability_availability(id).unwrap().grants.is_empty());
        }
        let mut stolen = g.clone();
        stolen.change_controller(stolen.object_ref(second), q);
        declare(&mut stolen, &[ally]);
        aim_all(&mut stolen, p, Target::Player(q));
        assert_eq!(stolen.state.stack.len(), 1);
        let mut blank = g.clone();
        let object = blank.object_ref(ally);
        blank.remove_abilities_exact(&[object], object, p, AnimationDuration::Permanent);
        declare(&mut blank, &[ally]);
        assert!(blank.state.stack.is_empty());
        assert_eq!(blank.state.pending, Pending::Priority);

        declare(&mut g, &[first, ally, unrelated]);
        aim_all(&mut g, p, Target::Player(q));
        assert_eq!(g.state.stack.len(), 4);
        for attacker in [first, ally] {
            for provider in [first, second] {
                let mut matching = g.state.stack.iter().filter(|item| {
                    item.controller == p
                        && item.source.unwrap().object == g.object_ref(attacker)
                        && item.attachment_trigger.as_ref().is_some_and(|grant| {
                            grant.grantor == g.object_ref(provider)
                                && grant.recipient == g.object_ref(attacker)
                                && grant.defender == Some(q)
                        })
                });
                assert!(matching.next().is_some());
                assert!(matching.next().is_none());
            }
        }
        // The second provider left and the lifelinking source changed zones.
        // Neither may replace a pending ability's exact source.
        g.move_object(second, Zone::Exile);
        g.move_object(ally, Zone::Graveyard);
        // Boggart Mischief is a noncreature Goblin. It gets no attack
        // triggers, but its own death observer sees the Goblin Assailant.
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), 5);
        assert_eq!(
            g.state.stack[4].source.unwrap().object,
            g.object_ref(kindred)
        );
        passes(&mut g);
        assert_eq!(g.state.players[q.index()].life, 19);
        assert_eq!(g.state.players[p.index()].life, 21);
        assert_eq!(g.state.stack.len(), 4);
        for _ in 0..4 {
            let source = g.state.stack.last().unwrap().source.unwrap().object;
            let before = g.state.players[p.index()].life;
            let opponent = g.state.players[q.index()].life;
            passes(&mut g);
            assert_eq!(g.state.players[q.index()].life, opponent - 1);
            assert_eq!(
                g.state.players[p.index()].life,
                before + if source.card == ally { 1 } else { 0 }
            );
        }
        assert_eq!(g.state.players[q.index()].life, 15);
        assert_eq!(g.state.players[p.index()].life, 23);
    }
}

#[test]
fn grant_targets_use_the_attackers_colors_and_exclude_creatures_already_attacking() {
    let giver = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(giver, &ATTACK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = spawn(&mut g, p, giver, Zone::Battlefield);
    let colorless = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let protected = put(&mut g, p.other(), "Cerulean Drake", Zone::Battlefield);
    let aim = Action::ChooseTarget {
        target: Target::Card(protected),
    };
    let mut red = g.clone();
    declare(&mut red, &[provider]);
    reject(&mut red, aim.clone());
    g.state.attackers.push(Attacker {
        card: provider,
        defender: Some(CombatDefender::Player(p.other())),
        blocked: false,
    });
    declare(&mut g, &[colorless]);
    branch(&mut g, aim);
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].source.unwrap().object,
        g.object_ref(colorless)
    );
    settle(&mut g);
    assert_eq!(g.object_view(protected).zone, Zone::Graveyard);
}

#[test]
fn copied_attack_grants_freeze_each_provider_origin_once_for_the_declaration() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ATTACK)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let printed = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    for _ in 0..40 {
        spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    }
    g.copy_to_controlled_subtype(
        p,
        "Bear",
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    let declared = [(); 4].map(|_| Attacker {
        card: put(&mut g, p, "Goblin Assailant", Zone::Battlefield),
        defender: Some(CombatDefender::Player(p.other())),
        blocked: false,
    });
    g.state.attackers.extend(declared.iter().cloned());
    let mut views = g.declared_attack_views(&declared);
    let mut child = g.clone();
    let expected = 41 * declared.len();
    Game::limit_next_legality_check(32 * expected);
    g.check_work(|| child.granted_creature_attack_triggers(&mut views))
        .expect("one frozen grant per copied provider");
    assert_eq!(child.state.pending_triggers.len(), expected);
    for item in &child.state.pending_triggers {
        let grant = item.attachment_trigger.as_ref().unwrap();
        assert_eq!(grant.origin.is_none(), grant.grantor.card == printed);
        assert_eq!(grant.origin, g.copied_grant_origin(grant.grantor));
        assert_eq!(item.source_ability_origin, grant.origin);
    }
    let stale = child.state.pending_triggers[0].attachment_trigger.clone();
    assert!(!child.queue_attack_trigger_with_grant(&views.sources[0], 0, stale, Some(1), Some(0)));
    assert_eq!(child.state.pending_triggers.len(), expected);
}

#[test]
fn attack_grants_share_isshin_and_ascension_observes_each_actual_occurrence() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ATTACK)]);
    let p = Player::P0;
    for width in [1, 40, 171] {
        for recipients in [0, width] {
            let mut g = scenario(p);
            let observer = put(&mut g, p, "Firebender Ascension", Zone::Battlefield);
            put(&mut g, p, "Isshin, Two Heavens as One", Zone::Battlefield);
            for _ in 0..2 {
                spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
            }
            let declared: Vec<_> = (0..width)
                .map(|i| Attacker {
                    card: put(
                        &mut g,
                        p,
                        if i < recipients {
                            "Goblin Assailant"
                        } else {
                            "Bear Cub"
                        },
                        Zone::Battlefield,
                    ),
                    defender: Some(CombatDefender::Player(p.other())),
                    blocked: false,
                })
                .collect();
            g.state.attackers.extend(declared.iter().cloned());
            Game::take_attack_multiplier_rows();
            let mut views = g.declared_attack_views(&declared);
            g.granted_creature_attack_triggers(&mut views);
            assert_eq!(
                Game::take_attack_multiplier_rows(),
                usize::from(recipients != 0)
            );
            let emitted = 2 * recipients;
            assert_eq!(g.state.pending_triggers.len(), emitted);
            assert!(
                g.state
                    .pending_triggers
                    .iter()
                    .all(|item| item.additional_triggers == 1)
            );
            let mut child = g.clone();
            Game::take_membership_work();
            Game::limit_next_legality_check(240 * g.state.objects.len() + 32 * emitted);
            g.check_work(|| child.observe_attack_triggers(p, &declared, &views, 0))
                .expect("associate each trigger with its exact declared source");
            let (_, probes) = Game::take_membership_work();
            assert!(probes >= emitted);
            let packets = &child.state.pending_triggers;
            assert_eq!(packets.len(), 4 * emitted);
            let (hits, observers) = packets.split_at(2 * emitted);
            let mut ids: Vec<_> = hits.iter().map(|hit| hit.id).collect();
            let mut links: Vec<_> = observers
                .iter()
                .map(|item| {
                    assert_eq!(item.source.unwrap().object, g.object_ref(observer));
                    item.related_stack.unwrap().id
                })
                .collect();
            ids.sort_unstable();
            ids.dedup();
            links.sort_unstable();
            assert_eq!(links, ids);
        }
    }
}

#[test]
fn attack_grants_charge_one_cohort_scan_and_one_dispatch_per_exact_pair() {
    // Non-Goblin providers let recipient count vary independently.
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ATTACK)]);
    let p = Player::P0;
    for width in [1, 40, 171] {
        for (providers, recipients) in [(1, width), (width, 1), (width, width)] {
            let mut g = scenario(p);
            for _ in 0..providers {
                spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
            }
            let army: Vec<_> = (0..width)
                .map(|i| Attacker {
                    card: put(
                        &mut g,
                        p,
                        if i < recipients {
                            "Goblin Assailant"
                        } else {
                            "Bear Cub"
                        },
                        Zone::Battlefield,
                    ),
                    defender: Some(CombatDefender::Player(p.other())),
                    blocked: false,
                })
                .collect();
            let emitted = providers * recipients;
            let size = g.state.objects.len();
            let budget = 240 * size + 20 * emitted;
            for attacking in [false, true] {
                if attacking {
                    g.state.attackers.extend(army.iter().cloned());
                }
                Game::take_creature_grant_rows();
                Game::limit_next_legality_check(budget);
                g.check_work(|| {
                    let layers = ability_evaluation::evaluate_abilities(&g);
                    for (i, attack) in army.iter().enumerate() {
                        let expected = if i < recipients { providers } else { 0 };
                        assert_eq!(
                            layers.result.objects[attack.card as usize].grants.len(),
                            expected
                        );
                    }
                })
                .expect("one shared recipient scan for the ability layer");
                assert_eq!(Game::take_creature_grant_rows(), (size, emitted));
                Game::limit_next_legality_check(budget);
                g.check_work(|| {
                    let query = g.characteristic_query();
                    for (i, attack) in army.iter().enumerate() {
                        let expected = if i < recipients { providers } else { 0 };
                        assert_eq!(
                            query
                                .ability_availability(attack.card)
                                .unwrap()
                                .grants
                                .len(),
                            expected
                        );
                    }
                })
                .expect("one shared standalone query");
                assert_eq!(Game::take_creature_grant_rows(), (size, emitted));
                let declared = if attacking { &army[..] } else { &[] };
                let before = ability_evaluation::EVALUATION_COUNT.get();
                Game::limit_next_legality_check(500 * size + 64 * emitted);
                let mut views = g
                    .check_work(|| g.declared_attack_views(declared))
                    .expect("capture the post-tap attacker views and matching grants together");
                assert_eq!(
                    ability_evaluation::EVALUATION_COUNT.get() - before,
                    usize::from(attacking)
                );
                let mut branch = g.clone();
                Game::limit_next_legality_check(64 * (size + emitted));
                g.check_work(|| branch.granted_creature_attack_triggers(&mut views))
                    .expect("dispatch walks frozen grant slots without rescanning their providers");
                let packets = &branch.state.pending_triggers;
                assert_eq!(packets.len(), if attacking { emitted } else { 0 });
                for (view, batch) in views.sources.iter().zip(packets.chunks_exact(providers)) {
                    let grants = &view.abilities.as_ref().unwrap().grants;
                    for (instance, item) in grants.iter().zip(batch) {
                        assert_eq!(item.source.unwrap().object, view.reference);
                        assert_eq!(
                            item.attachment_trigger.as_ref().unwrap().grantor,
                            instance.grantor
                        );
                    }
                }
            }
        }
    }
}
