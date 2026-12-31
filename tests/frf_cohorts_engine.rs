//! Per-player discard receipts, sampled cohorts, and attacking copies.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let ix = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut other = scenario(Q);
    other.restore(&before).unwrap();
    other
        .apply_index(other.actor().unwrap(), other.revision(), ix)
        .unwrap();
    assert_eq!(before, g.snapshot());
    act(g, action);
    assert_eq!(other.snapshot(), g.snapshot());
}

fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..40 {
        if done(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("unreached step {:?}", g.state.step)
}
const REDRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard {
                players: PlayerSet::Each,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::PerPlayer),
            },
            Instruction::DrawForRememberedControllersMinus(1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn redraw_counts_each_discard_after_all_choices_and_handles_empty_hands() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &REDRAW)]);
    for (own, theirs) in [(0usize, 1usize), (3, 2), (1, 3)] {
        let mut g = scenario(P);
        put(&mut g, P, "Rest in Peace", Zone::Battlefield);
        let mine: Vec<_> = (0..own)
            .map(|_| put(&mut g, P, "Island", Zone::Hand))
            .collect();
        let other: Vec<_> = (0..theirs)
            .map(|_| put(&mut g, Q, "Swamp", Zone::Hand))
            .collect();
        let cast_id = spawn(&mut g, P, spell, Zone::Hand);
        cast(&mut g, cast_id, None);
        passes(&mut g);
        for &card in &mine {
            assert_eq!(g.actor(), Some(P));
            act(&mut g, Action::Discard { card });
        }
        for &card in &other {
            assert_eq!(g.actor(), Some(Q));
            assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
            for &id in &mine {
                assert_eq!(g.object_view(id).zone, Zone::Hand);
                assert!(g.observe(Q).objects.iter().all(|o| o.id != id));
            }
            branch(&mut g, Action::Discard { card });
        }
        settle(&mut g);
        for id in mine.into_iter().chain(other) {
            assert_eq!(g.object_view(id).zone, Zone::Exile)
        }
        for (who, n) in [(P, own), (Q, theirs)] {
            let expected = n.saturating_sub(1);
            assert_eq!(
                g.state.players[who.index()].cards_drawn_this_turn as usize,
                expected
            );
            let hand: Vec<_> = g
                .observe(who)
                .objects
                .into_iter()
                .filter(|o| o.zone == Zone::Hand && o.owner == who)
                .collect();
            assert_eq!(hand.len(), expected);
            assert!(
                g.observe(who.other())
                    .objects
                    .iter()
                    .all(|o| hand.iter().all(|c| o.id != c.id))
            );
        }
    }
}

const PUMP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::add_mana(
                ManaUnit::Colored(ChoiceColor::Red),
                AmountValue::Stat(StatValue::AttackingCreatures),
            ),
            Instruction::GrantAttackingCreatureActivationUntilEndOfTurn(0),
        ],
    ),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &authored::CardExtras {
        self_granted_activation_templates: &[0],
        ..authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn attacking_grant_tracks_its_exact_cohort_even_outside_combat() {
    let spell = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &PUMP)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let id = spawn(&mut g, P, spell, Zone::Hand);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [first, second] {
        act(&mut g, Action::Attack { card })
    }
    act(&mut g, Action::FinishAttackers);
    cast(&mut g, id, None);
    let idx = ChoiceColor::Red.index();
    let before = g.state.players[P.index()].mana[idx];
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana[idx], before + 2);
    let rows = g.observe(P).self_granted_abilities.unwrap();
    assert_eq!(rows.len(), 2);
    let grant = |source| Action::AnnounceSelfGrantedAbility {
        source,
        grant_timestamp: rows[0].timestamp,
        counter_payment: Counters::default(),
    };
    let invalid = grant(g.object_ref(idle));
    reject(&mut g, invalid);
    let action = grant(g.object_ref(first));
    branch(&mut g, action.clone());
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, first), (3, 2));
    advance(&mut g, |g| g.state.step == Step::Main2);
    g.state.players[P.index()].mana[idx] = 1;
    assert!(g.legal_actions().contains(&action));
    let next = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let invalid = grant(g.object_ref(next));
    reject(&mut g, invalid);
    g.move_object(second, Zone::Exile);
    g.move_object(second, Zone::Battlefield);
    let invalid = grant(g.object_ref(second));
    reject(&mut g, invalid);
    let turn = g.state.turn;
    advance(&mut g, |g| g.state.turn != turn);
    assert!(g.observe(P).self_granted_abilities.is_none());
    assert_eq!(stats(&g, first), (2, 2));
}

const SMALL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::TakeCreaturesWithPowerAtMostUntilEndTurn(3)],
    ),
    ..CardRules::EMPTY
};
const BIG: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::TakeCreaturesWithPowerAtLeastUntilEndTurn(4)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn signed_power_is_sampled_once_before_stealing_untapping_and_haste() {
    let spell = Card::from_name("Divination").unwrap();
    for (big, rules) in [(false, &SMALL), (true, &BIG)] {
        let _rules = fixture_rules::activate(&[(spell, rules)]);
        let mut g = scenario(P);
        put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
        let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let three = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let four = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let negative = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[negative as usize].growth.power = -3;
        for id in [own, three, four, negative] {
            g.state.objects[id as usize].tapped = true
        }
        let id = spawn(&mut g, P, spell, Zone::Hand);
        cast(&mut g, id, None);
        g.add_counter(four, CounterKind::PlusOne, 1);
        passes(&mut g);
        for id in [own, three, four, negative] {
            let hit = (id == four) == big;
            assert_eq!(
                g.object_view(id).controller,
                if hit || id == own { P } else { Q }
            );
            assert_eq!(g.object_view(id).tapped, !hit);
            assert_eq!(g.keywords(id).contains(Keywords::HASTE), hit);
        }
        if !big {
            assert_eq!(stats(&g, three), (4, 4));
        }
        let turn = g.state.turn;
        advance(&mut g, |g| g.state.turn != turn);
        for id in [three, four, negative] {
            assert_eq!(g.object_view(id).controller, Q);
            assert!(!g.keywords(id).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn temporary_control_indexes_existing_bases_once_per_cohort() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SMALL)]);
    let [small, large] = [12, 48].map(|width| {
        let mut g = scenario(P);
        let recipients: Vec<_> = (0..width)
            .map(|_| {
                let id = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
                g.object_ref(id)
            })
            .collect();
        [1, 2].map(|round| {
            // Count just the baseline index on an independent branch. The
            // repeat visits the existing bases and the same recipients once.
            let mut probe = g.clone();
            Game::take_control_batch_rows();
            probe.ensure_control_bases(recipients.iter().copied());
            assert_eq!(Game::take_control_batch_rows(), round * width);

            let id = spawn(&mut g, P, spell, Zone::Hand);
            cast(&mut g, id, None);
            Game::take_control_batch_rows();
            passes(&mut g);
            let work = Game::take_control_batch_rows();
            let controls = g.state.controls.as_ref().unwrap();
            assert_eq!(controls.bases.len(), width);
            assert_eq!(controls.effects.len(), round * width);
            assert!(controls.bases.iter().all(|base| base.controller == Q));
            assert!(
                recipients
                    .iter()
                    .all(|r| g.object_view(r.card).controller == P)
            );
            work
        })
    });
    // Full resolution also refreshes controllers and runs state-based actions.
    // Quadrupling the cohort must at most quadruple total work on either pass.
    for (few, many) in small.into_iter().zip(large) {
        assert!(few > 0 && many <= 4 * few, "12 cost {few}, 48 cost {many}");
    }
}

const RIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::Attacking,
            })),
            program: &[Instruction::CreateTargetCopyTappedAttackingUntilEndOfCombat { ability: 1 }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};

#[test]
fn attacking_copies_choose_defenders_and_exile_independently_of_the_source() {
    let card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(card, &RIDER)]);
    let mut g = scenario(P);
    let src = spawn(&mut g, P, card, Zone::Battlefield);
    let donor = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, P, "Doubling Season", Zone::Battlefield);
    let walker = put(&mut g, Q, "Gideon of the Trials", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 8);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [src, donor] {
        act(&mut g, Action::Attack { card })
    }
    act(&mut g, Action::FinishAttackers);
    for id in [src, idle] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        )
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    let mut stale = g.clone();
    stale.move_object(donor, Zone::Exile);
    settle(&mut stale);
    assert!(stale.controlled_token_ids(P).next().is_none());
    g.move_object(src, Zone::Exile);
    passes(&mut g);
    for defender in [defender, CombatDefender::Player(Q)] {
        branch(&mut g, Action::ChooseEntryAttackingDefender { defender });
    }
    let copies: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(copies.len(), 2);
    assert_eq!(g.declared_attackers_this_turn(P), 2);
    for &copy in &copies {
        assert_eq!(g.object_view(copy).card, Card::HillGiant);
        assert!(g.object_view(copy).tapped);
        assert!(!g.keywords(copy).contains(Keywords::HASTE));
        assert!(g.state.attackers.iter().any(|a| a.card == copy));
    }
    advance(&mut g, |g| {
        g.state.step == Step::EndCombat && !g.state.stack.is_empty()
    });
    settle(&mut g);
    assert!(copies.iter().all(|&copy| !g.on_battlefield(copy)));
    assert!(g.on_battlefield(donor));
}
