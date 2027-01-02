//! Recipient-owned attack and target triggers granted by static abilities.
use crate::{forks::branch, support::*};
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
        settle(&mut g);
        assert_eq!(g.state.players[q.index()].life, 16);
        assert_eq!(g.state.players[p.index()].life, 22);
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
    let views = g.declared_attack_views(&declared);
    let mut child = g.clone();
    let expected = 41 * declared.len();
    Game::limit_next_legality_check(32 * expected);
    g.check_work(|| child.granted_creature_attack_triggers(&declared, &views))
        .expect("one lookup per copied provider");
    assert_eq!(child.state.pending_triggers.len(), expected);
    for item in &child.state.pending_triggers {
        let grant = item.attachment_trigger.as_ref().unwrap();
        assert_eq!(grant.origin.is_none(), grant.grantor.card == printed);
        assert_eq!(grant.origin, g.copied_grant_origin(grant.grantor));
        assert_eq!(item.source_ability_origin, grant.origin);
    }
    let stale = child.state.pending_triggers[0].attachment_trigger.clone();
    assert!(!child.queue_attack_trigger_with_grant(&views[0].0, 0, stale, Some(1), Some(0)));
    assert_eq!(child.state.pending_triggers.len(), expected);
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
                let views = g.declared_attack_views(declared);
                assert_eq!(
                    ability_evaluation::EVALUATION_COUNT.get() - before,
                    usize::from(attacking)
                );
                let mut branch = g.clone();
                Game::limit_next_legality_check(64 * (size + emitted));
                g.check_work(|| branch.granted_creature_attack_triggers(declared, &views))
                    .expect("dispatch walks frozen grant slots without rescanning their providers");
                let packets = &branch.state.pending_triggers;
                assert_eq!(packets.len(), if attacking { emitted } else { 0 });
                for ((view, _), batch) in views.iter().zip(packets.chunks_exact(providers)) {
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
