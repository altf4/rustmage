//! Recipient-specific prevention, regeneration durations and source history.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const SHIELD: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        &[Instruction::PreventNextCombatDamageToController(
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::RedirectControlledDamageToSource,
        )],
    }],
    ..CardRules::EMPTY
};

fn event(g: &Game, dealer: CardId, target: Target, amount: i128, combat: bool) -> DamageEvent {
    DamageEvent {
        source: g.damage_source(dealer),
        target,
        amount,
        combat,
        preventable: true,
    }
}
fn hits(g: &mut Game, events: &[DamageEvent]) {
    g.apply_damage_batch(events);
    g.advance_replacements(true);
}
fn activate(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
    settle(g);
}

#[test]
fn finite_combat_shields_survive_other_events_departure_and_redirection() {
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &SHIELD), (Card::HillGiant, &REDIRECT)]);
    for p in [P, Q] {
        let mut g = scenario(p);
        let other = p.other();
        let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let friendly = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let dealer = put(&mut g, other, "Bear Cub", Zone::Battlefield);
        let walker = put(&mut g, p, "Liliana, Dreadhorde General", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 8);
        for _ in 0..2 {
            activate(&mut g, provider);
        }
        g.move_object(provider, Zone::Graveyard);
        let you = Target::Player(p);
        let first = event(&g, dealer, you, 2, true);
        let unrelated = [
            event(&g, dealer, you, 1, false),
            event(&g, dealer, Target::Card(walker), 1, true),
            event(&g, dealer, Target::Player(other), 2, true),
            DamageEvent {
                preventable: false,
                ..first
            },
        ];
        hits(&mut g, &unrelated);
        assert_eq!(g.state.players[p.index()].life, 17);
        assert_eq!(g.state.players[other.index()].life, 18);
        let shields = g.observe(other).creature_damage_shields;
        assert_eq!(shields.len(), 2);
        assert!(shields.iter().all(|shield|matches!(shield.scope,
            CreatureDamageShieldScope::NextDamage{recipient,remaining:1,combat_only:true} if recipient.target==you)));
        let mut redirected = g.clone();
        let body = put(&mut redirected, p, "Hill Giant", Zone::Battlefield);
        hits(&mut redirected, &[first]);
        let redirect = redirected
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a,Action::ChooseReplacement{source,..} if source.card==body))
            .unwrap();
        branch(&mut redirected, redirect);
        assert_eq!(redirected.object_view(body).damage, 2);
        assert_eq!(redirected.observe(p).creature_damage_shields.len(), 2);
        let mut expired = g.clone();
        expired.finish_cleanup();
        assert!(expired.observe(p).creature_damage_shields.is_empty());

        let hit = event(&g, friendly, you, 1, true);
        hits(&mut g, &[hit]);
        let choices = g.legal_actions();
        let preventions: Vec<_> = choices
            .into_iter()
            .filter(|a| matches!(a, Action::ChooseDamagePrevention { .. }))
            .collect();
        assert_eq!(preventions.len(), 2);
        branch(&mut g, preventions[1].clone());
        assert_eq!(g.observe(p).creature_damage_shields.len(), 1);
        assert_eq!(g.state.players[p.index()].life, 17);
        hits(&mut g, &[first]);
        assert!(g.observe(p).creature_damage_shields.is_empty());
        assert_eq!(g.state.players[p.index()].life, 16);
    }
}

#[test]
fn simultaneous_prevention_splits_only_across_other_preventable_combat_hits() {
    const THREE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventNextCombatDamageToController(
                AmountValue::Fixed(3),
            )],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::Shock, &THREE)]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let vampire = put(&mut g, Q, "Vampire Nighthawk", Zone::Battlefield);
    let body = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let you = Target::Player(P);
    let first = event(&g, vampire, you, 3, true);
    let ordinary = event(&g, body, you, 2, false);
    let immune = DamageEvent {
        combat: true,
        preventable: false,
        ..ordinary
    };
    let mut alone = g.clone();
    hits(&mut alone, &[first, ordinary, immune]);
    assert!(alone.observe(P).replacement_choice.is_none());
    assert_eq!(alone.state.players[P.index()].life, 16);
    assert_eq!(alone.state.players[Q.index()].life, 20);

    let second = event(&g, body, you, 1, true);
    hits(&mut g, &[first, ordinary, immune, second]);
    let order = g.observe(P).replacement_choice.unwrap().damage_event_order;
    let index = order
        .iter()
        .find(|hit| hit.event.source.object == vampire)
        .unwrap()
        .index;
    branch(&mut g, Action::ChooseDamageEvent { index });
    let available = g.observe(P).replacement_choice.unwrap().damage_preventions;
    let mut amounts: Vec<_> = available
        .iter()
        .map(|v| {
            let DamagePreventionKind::RecipientThisTurn { amount, .. } = v.kind else {
                panic!("finite shield")
            };
            amount
        })
        .collect();
    amounts.sort_unstable();
    assert_eq!(amounts, [2, 3]);
    let DamagePreventionKind::RecipientThisTurn { id, .. } = available[0].kind else {
        unreachable!()
    };
    let spend = |amount| Action::ChooseDamagePrevention {
        source: available[0].source,
        prevention: DamagePreventionKind::RecipientThisTurn { id, amount },
    };
    reject(&mut g, spend(1));
    branch(&mut g, spend(2));
    assert_eq!(g.state.players[P.index()].life, 15);
    assert_eq!(g.state.players[Q.index()].life, 21);
    assert!(g.observe(P).creature_damage_shields.is_empty());
}

const REGENERATING: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[Instruction::Regenerate(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
const BURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::damage(4),
            Instruction::ProhibitRegenerationThisTurn(Subject::Targets),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::all_targets(TargetMove::Destroy {
            regenerate: true,
        })],
    ),
    ..CardRules::EMPTY
};
fn burn(g: &mut Game, target: CardId) {
    let card = put(g, P, "Divination", Zone::Hand);
    cast(g, card, Some(Target::Card(target)));
}
fn finish_burn(g: &mut Game, target: CardId) {
    act(g, Action::Pass);
    branch(g, Action::Pass);
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 1);
    assert!(g.observe(Q).library_choice.is_none());
    for p in [P, Q] {
        assert_eq!(
            g.observe(p).regeneration_prohibited_this_turn,
            [g.object_ref(target)]
        );
    }
    let top = g.top_library_card(P).unwrap();
    branch(
        g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(g);
}
fn destroy(g: &mut Game, target: CardId) {
    let card = put(g, P, "Shock", Zone::Hand);
    cast(g, card, Some(Target::Card(target)));
    settle(g);
}

#[test]
fn regeneration_ban_follows_the_legal_target_even_through_prevention_or_redirection() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &REGENERATING),
        (Card::Divination, &BURN),
        (Card::Shock, &DESTROY),
        (Card::HillGiant, &REDIRECT),
    ]);
    for redirect in [false, true] {
        let mut g = scenario(P);
        let victim = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let protector = if redirect {
            Some(put(&mut g, P, "Hill Giant", Zone::Battlefield))
        } else {
            g.add_counter(victim, CounterKind::Shield, 1);
            None
        };
        activate(&mut g, victim);
        burn(&mut g, victim);
        finish_burn(&mut g, victim);
        assert_eq!(g.object_view(victim).damage, 0);
        assert_eq!(g.counter_count(victim, CounterKind::Shield), 0);
        if let Some(protector) = protector {
            assert_eq!(g.object_view(protector).damage, 4);
        }
        // The prohibition never disables the activation or counter replacements.
        activate(&mut g, victim);
        assert_eq!(g.observe(P).regeneration_shields.len(), 2);
        let mut indestructible = g.clone();
        indestructible.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        destroy(&mut indestructible, victim);
        assert!(indestructible.on_battlefield(victim));
        g.add_counter(victim, CounterKind::Shield, 1);
        destroy(&mut g, victim);
        assert_eq!(g.counter_count(victim, CounterKind::Shield), 0);
        assert!(g.on_battlefield(victim));
        destroy(&mut g, victim);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        assert!(g.observe(P).regeneration_prohibited_this_turn.is_empty());
        assert!(g.observe(P).regeneration_shields.is_empty());
    }
}

#[test]
fn lethal_damage_ignores_regeneration_but_a_stale_target_skips_the_remaining_instructions() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &REGENERATING),
        (Card::Divination, &BURN),
        (Card::Shock, &DESTROY),
    ]);
    let mut g = scenario(P);
    let victim = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    activate(&mut g, victim);
    burn(&mut g, victim);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.observe(P).library_choice.is_none());
    assert!(
        stale
            .observe(P)
            .regeneration_prohibited_this_turn
            .is_empty()
    );
    assert_eq!(stale.object_view(victim).damage, 0);
    finish_burn(&mut g, victim);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert!(g.observe(P).regeneration_prohibited_this_turn.is_empty());
}

#[test]
fn a_new_incarnation_or_cleanup_restores_regeneration() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &REGENERATING),
        (Card::Divination, &BURN),
        (Card::Shock, &DESTROY),
    ]);
    for blink in [true, false] {
        let mut g = scenario(P);
        let victim = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        g.add_counter(victim, CounterKind::Shield, 1);
        burn(&mut g, victim);
        finish_burn(&mut g, victim);
        if blink {
            g.move_object(victim, Zone::Exile);
            g.move_object(victim, Zone::Battlefield);
        } else {
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(g.state.active, Q);
            g.state.players[P.index()].mana = [8; 6];
            act(&mut g, Action::Pass);
        }
        assert!(g.observe(P).regeneration_prohibited_this_turn.is_empty());
        activate(&mut g, victim);
        if !blink {
            act(&mut g, Action::Pass);
        }
        destroy(&mut g, victim);
        assert!(g.on_battlefield(victim));
        assert!(g.object_view(victim).tapped);
        assert!(g.observe(P).regeneration_shields.is_empty());
    }
}

const HIT_CONTROLLER: TargetRule = TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::DealtDamageToControllerThisTurn,
};
const RETALIATE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::WHITE),
        TargetPlan::Single(TargetSpec::one(HIT_CONTROLLER)),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};

#[test]
fn dealt_damage_target_uses_exact_source_and_the_activations_controller_at_resolution() {
    const FIRST: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventNextDamageToController(
                AmountValue::Fixed(1),
            )],
        ),
        ..CardRules::EMPTY
    };
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &RETALIATE), (Card::Shock, &FIRST)]);
    for p in [P, Q] {
        let q = p.other();
        let mut g = scenario(p);
        let watcher = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let [opponent, prevented, wrong, walker_hit, stale] =
            [(); 5].map(|_| put(&mut g, q, "Bear Cub", Zone::Battlefield));
        let walker = put(&mut g, p, "Liliana, Dreadhorde General", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 8);
        let friendly = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let announce = Action::AnnounceActivate {
            card: watcher,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let shield = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shield, None);
        settle(&mut g);
        let you = Target::Player(p);
        let unrelated = [
            event(&g, prevented, you, 1, false),
            event(&g, wrong, Target::Player(q), 2, false),
            event(&g, walker_hit, Target::Card(walker), 2, true),
        ];
        hits(&mut g, &unrelated);
        g.lose_life(p, 1);
        g.give_priority();
        reject(&mut g, announce.clone());
        let dealt = [
            event(&g, opponent, you, 1, true),
            event(&g, friendly, you, 1, false),
            event(&g, stale, you, 1, false),
        ];
        hits(&mut g, &dealt);
        g.move_object(stale, Zone::Exile);
        g.move_object(stale, Zone::Battlefield);
        g.give_priority();
        let mut expired = g.clone();
        expired.begin_step(Step::Cleanup);
        expired.finish_cleanup();
        assert!(!expired.activation_target_matches(
            HIT_CONTROLLER,
            p,
            expired.object_ref(watcher),
            Target::Card(opponent)
        ));
        branch(&mut g, announce);
        let select = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        for id in [watcher, prevented, wrong, walker_hit, stale] {
            reject(&mut g, select(id));
        }
        for id in [friendly, opponent] {
            let mut live = g.clone();
            branch(&mut live, select(id));
            pay(&mut live);
            let mut gone = live.clone();
            gone.move_object(id, Zone::Exile);
            gone.move_object(id, Zone::Battlefield);
            settle(&mut gone);
            assert!(gone.on_battlefield(id));
            live.change_controller(live.object_ref(watcher), q);
            let controller = live.object_view(id).controller;
            live.change_controller(live.object_ref(id), controller.other());
            settle(&mut live);
            assert_eq!(live.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn player_damage_index_is_local_to_the_payment_projection() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let g = &mut scenario(P);
    let source = put(g, P, "Grizzly Bears", Zone::Battlefield);
    let dealer = put(g, P, "Hill Giant", Zone::Battlefield);
    let exact = g.object_ref(dealer);
    let target = Target::Card(dealer);
    let source = g.object_ref(source);
    let goal = FundingGoal {
        actor: P,
        required: [0, 0, 0, 1, 0, 0],
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(g, &goal);
    ability_evaluation::during_visit(g, || {
        assert!(!g.activation_target_matches(HIT_CONTROLLER, P, source, target));
        assert!(world.visit_mana_damage(exact, None, 1, &mut |projected| {
            ability_evaluation::during_visit(projected, || {
                assert!(g.target_matches_in_world(
                    projected,
                    HIT_CONTROLLER,
                    P,
                    source,
                    target,
                    None
                ));
                assert!(!g.target_matches_in_world(
                    projected,
                    HIT_CONTROLLER,
                    Q,
                    source,
                    target,
                    None
                ));
            });
            true
        }));
        assert!(!g.activation_target_matches(HIT_CONTROLLER, P, source, target));
    });
    assert!(g.observe(P).player_damage_history.is_empty());
}

#[test]
fn source_and_recipient_history_is_indexed_once_per_visit_including_negative_lookups() {
    for n in [40, 171] {
        let mut g = scenario(P);
        g.state.players[Q.index()].life = 1000;
        let source = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let dealers: Vec<_> = (0..n)
            .map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        let damage: Vec<_> = dealers
            .iter()
            .map(|&id| event(&g, id, Target::Player(Q), 1, false))
            .collect();
        hits(&mut g, &damage);
        let source = g.object_ref(source);
        let mut targets = Vec::new();
        Game::take_relation_reads();
        Game::limit_next_legality_check(200 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                assert!(!g.visit_targets(HIT_CONTROLLER, P, source, |_| panic!("wrong player")));
                assert!(!g.visit_targets(HIT_CONTROLLER, Q, source, |target| {
                    targets.push(target);
                    false
                }));
            })
        })
        .expect("one visit must cover every source and both recipient lookups");
        assert_eq!(
            targets,
            dealers
                .iter()
                .copied()
                .map(Target::Card)
                .collect::<Vec<_>>()
        );
        assert_eq!(Game::take_relation_reads(), n);
    }
}
