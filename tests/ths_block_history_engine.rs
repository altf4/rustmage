//! Declared blocking relationships have distinct combat and turn durations.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const EXTRA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

const BLOCKER: CardRules = CardRules {
    effect: Effect::Creature(0, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(None)],
    }],
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if goal(g) {
            return;
        }
        match g.state.pending {
            Pending::Priority => act(g, Action::Pass),
            Pending::Damage => {
                let range = g.damage_assignment_range().unwrap();
                act(
                    g,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            ref pending => panic!("unexpected combat decision {pending:?}"),
        }
    }
    panic!("combat checkpoint not reached");
}

fn extra(g: &mut Game) {
    let spell = put(g, P, "Divination", Zone::Hand);
    cast(g, spell, None);
    settle(g);
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    reach(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    reach(g, |g| g.state.pending == Pending::Blockers);
}
fn block(g: &mut Game, pairs: &[(CardId, CardId)]) {
    for &(blocker, attacker) in pairs {
        act(g, Action::Block { blocker, attacker });
    }
    branch(g, Action::FinishBlockers);
}

#[test]
fn earlier_blockers_and_current_blockers_do_not_share_a_visit_index() {
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCKER), (Card::Divination, &EXTRA)]);
    let mut g = scenario(P);
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let [x, y] = [(); 2].map(|_| put(&mut g, Q, "Grizzly Bears", Zone::Battlefield));
    extra(&mut g);
    attack(&mut g, &[a]);
    block(&mut g, &[(x, a)]);
    attack(&mut g, &[b]);
    block(&mut g, &[(y, b)]);
    let [x, y] = [x, y].map(|id| g.object_ref(id));
    assert!(g.permanent_blocked_this_turn(x));
    assert!(!g.declared_block_this_combat(x));
    assert!(g.declared_block_this_combat(y));
    for current_first in [false, true] {
        ability_evaluation::during_visit(&g, || {
            if current_first {
                assert!(!g.declared_block_this_combat(x));
            }
            assert!(g.permanent_blocked_this_turn(x));
            assert!(!g.declared_block_this_combat(x));
            assert!(g.permanent_blocked_this_turn(y));
            assert!(g.declared_block_this_combat(y));
        });
    }
}

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
const REMEMBER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::ScheduleEndCombatThisTurnWithTargets { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::TapCreaturesBlockedByDelayedObjectsThisTurn],
    )],
    ..CardRules::EMPTY
};
fn remember(g: &mut Game, ids: &[CardId]) {
    let card = put(g, P, "Shock", Zone::Hand);
    g.state.players[P.index()].mana = [8; 6];
    let targets = ids.iter().copied().map(Target::Card).collect::<Vec<_>>();
    announce(g, card, &targets);
}
fn trigger(g: &mut Game) {
    let delayed = g.observe(Q).delayed_steps.unwrap();
    assert_eq!(delayed.len(), 1);
    assert_eq!(delayed[0].expires_turn, Some(g.state.turn));
    reach(g, |g| {
        g.state.step == Step::EndCombat && !g.state.stack.is_empty()
    });
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, P);
    assert!(g.state.stack[0].targets.is_empty());
    act(g, Action::Pass);
    branch(g, Action::Pass);
    assert!(g.observe(P).delayed_steps.is_none());
}
fn next_upkeep(g: &mut Game) {
    g.state.step = Step::End;
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.step, Step::Upkeep);
}

#[test]
fn declared_pairs_survive_departure_and_deduplicate_across_targets_and_removed_attackers() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BLOCKER),
        (Card::HillGiant, &ATTACKER),
        (Card::Shock, &REMEMBER),
    ]);
    for before_blocks in [true, false] {
        let mut g = scenario(P);
        let [a, b, c, d] = [(); 4].map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield));
        let [x, y] = [(); 2].map(|_| put(&mut g, Q, "Grizzly Bears", Zone::Battlefield));
        let pairs = [(x, a), (y, a), (x, b), (y, c)];
        if before_blocks {
            g.tap_objects_as(Q, &[x, y]);
            remember(&mut g, &[x, y]);
            settle(&mut g);
            assert!(!g.object_view(x).tapped && !g.object_view(y).tapped);
        }
        attack(&mut g, &[a, b, c, d]);
        block(&mut g, &pairs);
        if !before_blocks {
            remember(&mut g, &[x, y]);
            settle(&mut g);
        }
        let observed =
            pairs.map(|(blocker, attacker)| (g.object_ref(blocker), g.object_ref(attacker)));
        let mut both = g.clone();
        trigger(&mut both);
        assert_eq!(
            both.observe(P).next_controller_untap_locks,
            [a, b, c].map(|id| both.object_ref(id))
        );
        g.move_object(x, Zone::Graveyard);
        g.remove_from_combat(b, g.object_ref(b));
        g.move_object(c, Zone::Exile);
        g.move_object(c, Zone::Battlefield);
        let old = g.object_ref(y);
        g.change_controller(old, P);
        for p in [P, Q] {
            assert_eq!(g.observe(p).declared_block_pairs_this_turn, observed);
        }
        assert!(!g.object_view(a).tapped);
        trigger(&mut g);
        assert!(g.object_view(a).tapped && g.object_view(b).tapped);
        assert!(!g.object_view(c).tapped && !g.object_view(d).tapped);
        let locks = [a, b].map(|id| g.object_ref(id));
        assert_eq!(g.observe(Q).next_controller_untap_locks, locks);
        reach(&mut g, |g| g.state.step == Step::Main2);
        next_upkeep(&mut g);
        assert_eq!(g.state.active, Q);
        assert!(g.observe(Q).declared_block_pairs_this_turn.is_empty());
        assert_eq!(g.observe(Q).next_controller_untap_locks, locks);
        next_upkeep(&mut g);
        assert_eq!(g.state.active, P);
        assert!(g.object_view(a).tapped && g.object_view(b).tapped);
        assert!(g.observe(P).next_controller_untap_locks.is_empty());
    }
}

#[test]
fn earlier_declarations_count_for_the_delayed_ability_but_current_combat_trample_stays_local() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BLOCKER),
        (Card::HillGiant, &ATTACKER),
        (Card::Shock, &REMEMBER),
        (Card::Divination, &EXTRA),
    ]);
    let mut g = scenario(P);
    let [old, new] = [(); 2].map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield));
    let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    extra(&mut g);
    attack(&mut g, &[old]);
    block(&mut g, &[(blocker, old)]);
    reach(&mut g, |g| g.state.step == Step::EndCombat);
    remember(&mut g, &[blocker]);
    settle(&mut g);
    attack(&mut g, &[new]);
    block(&mut g, &[(blocker, new)]);
    let removal = put(&mut g, P, "Ride Down", Zone::Hand);
    g.state.players[P.index()].mana = [8; 6];
    cast(&mut g, removal, Some(Target::Card(blocker)));
    settle(&mut g);
    assert!(!g.on_battlefield(blocker));
    assert!(!g.keywords(old).contains(Keywords::TRAMPLE));
    assert!(g.keywords(new).contains(Keywords::TRAMPLE));
    trigger(&mut g);
    assert_eq!(
        g.observe(P).next_controller_untap_locks,
        [old, new].map(|id| g.object_ref(id))
    );
}

#[test]
fn entering_blocking_and_targets_lost_before_resolution_do_not_supply_a_declaration() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BLOCKER),
        (Card::HillGiant, &ATTACKER),
        (Card::Shock, &REMEMBER),
    ]);
    let mut g = scenario(P);
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield));
    let x = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut g, &[a, b]);
    block(&mut g, &[(x, a)]);
    let y = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.enter_blocking(&[(g.object_ref(y), g.object_ref(b))]);
    assert_eq!(g.state.blocks.len(), 2);
    assert_eq!(
        g.observe(P).declared_block_pairs_this_turn,
        [(g.object_ref(x), g.object_ref(a))]
    );
    remember(&mut g, &[x, y]);
    let mut invalid = g.clone();
    invalid.move_object(x, Zone::Exile);
    invalid.move_object(y, Zone::Exile);
    settle(&mut invalid);
    assert!(invalid.observe(P).delayed_steps.is_none());
    g.move_object(x, Zone::Exile);
    settle(&mut g);
    let packet = &g.observe(P).delayed_steps.unwrap()[0].item;
    assert_eq!(
        packet.event_object.as_ref().unwrap().object,
        g.object_ref(y)
    );
    assert!(
        packet
            .event_object
            .as_ref()
            .unwrap()
            .semantic_objects
            .is_none()
    );
    trigger(&mut g);
    assert!(g.observe(P).next_controller_untap_locks.is_empty());
    assert!(!g.object_view(a).tapped && !g.object_view(b).tapped);
}

#[test]
fn choosing_zero_targets_still_creates_a_counterable_end_of_combat_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &REMEMBER)]);
    let mut g = scenario(P);
    let body = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    remember(&mut g, &[]);
    settle(&mut g);
    let delayed = g
        .observe(P)
        .delayed_steps
        .expect("the untargeted spell resolved");
    assert_eq!(delayed.len(), 1);
    assert!(delayed[0].item.event_object.is_none());
    attack(&mut g, &[body]);
    block(&mut g, &[]);
    let mut resolved = g.clone();
    trigger(&mut resolved);
    assert!(resolved.observe(Q).next_controller_untap_locks.is_empty());

    reach(&mut g, |g| g.state.step == Step::EndCombat);
    let target = Target::Stack(g.state.stack[0].id);
    let counter = put(&mut g, Q, "Disallow", Zone::Hand);
    act(&mut g, Action::Pass);
    g.state.players[Q.index()].mana = [0, 2, 0, 0, 0, 1];
    cast(&mut g, counter, Some(target));
    settle(&mut g);
    assert!(g.state.stack.is_empty());
    assert!(g.observe(Q).delayed_steps.is_none());
    assert!(g.observe(P).next_controller_untap_locks.is_empty());
}

#[test]
fn a_packet_created_after_the_last_combat_expires_and_does_not_wait_for_another_turn() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &REMEMBER)]);
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.step = Step::Main2;
    remember(&mut g, &[body]);
    settle(&mut g);
    assert_eq!(
        g.observe(Q).delayed_steps.unwrap()[0].expires_turn,
        Some(g.state.turn)
    );
    next_upkeep(&mut g);
    assert!(g.observe(P).delayed_steps.is_none());
    attack(&mut g, &[body]);
    block(&mut g, &[]);
    reach(&mut g, |g| g.state.step == Step::EndCombat);
    assert!(g.state.stack.is_empty());
}

#[test]
fn a_large_block_history_uses_one_pair_scan_and_preserves_longer_locks() {
    for n in [40, 171] {
        let mut g = scenario(P);
        let attackers: Vec<_> = (0..n)
            .map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield))
            .collect();
        let blockers: Vec<_> = (0..n)
            .map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield))
            .collect();
        for (&x, &a) in blockers.iter().zip(&attackers).rev() {
            g.state.selected_blocks.push((x, a));
        }
        g.record_declared_blockers(&blockers);
        g.finish_declared_block_combat();
        let blockers: Vec<_> = blockers.iter().map(|&id| g.object_ref(id)).collect();
        Game::take_relation_reads();
        Game::limit_next_legality_check(100 * g.state.objects.len());
        let ids = g
            .check_work(|| g.creatures_blocked_by_this_turn(blockers))
            .expect("one indexed pair scan");
        assert_eq!(ids.len(), n);
        assert_eq!(Game::take_relation_reads(), n);
        g.prevent_controller_untap_steps(vec![attackers[0]], 2);
        g.prevent_next_controller_untaps(ids);
        let mut expected = vec![g.object_ref(attackers[0])];
        expected.extend(attackers.iter().map(|&id| g.object_ref(id)));
        assert_eq!(g.observe(Q).next_controller_untap_locks, expected);
    }
}
