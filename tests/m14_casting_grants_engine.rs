//! One-shot cast permissions follow the committed spell face and caster.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const NEXT_SORCERY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantNextSorceryFlashThisTurn,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
const NEXT_CREATURE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantNextCreatureFlashUncounterableAndEntryCounter],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn grants() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &NEXT_SORCERY),
        (Card::from_name("Shock").unwrap(), &NEXT_CREATURE),
    ])
}

fn grant(g: &mut Game, name: &str) {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, None);
    settle(g);
}

fn pay_branch(g: &mut Game) {
    let action = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayCosts { .. }))
        .unwrap();
    branch(g, action);
}

#[test]
fn suspending_leaves_both_next_sorcery_grants_for_one_committed_cast() {
    let _rules = grants();
    let mut g = scenario(P);
    g.state.step = Step::Upkeep;
    let bolt = put(&mut g, P, "Rift Bolt", Zone::Hand);
    let suspend = Action::AnnounceSuspend {
        object: g.object_ref(bolt),
    };
    let [first, second] = [(); 2].map(|_| put(&mut g, P, "Divination", Zone::Hand));
    reject(&mut g, suspend.clone());
    reject(&mut g, Action::AnnounceCast { card: first });
    for _ in 0..2 {
        grant(&mut g, "Opt");
    }
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    branch(&mut g, suspend);
    branch(
        &mut g,
        Action::PaySuspend {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    assert_eq!(g.counter_count(bolt, CounterKind::Time), 1);
    let checkpoint = g.snapshot();
    branch(&mut g, Action::AnnounceCast { card: first });
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    assert!(
        g.observe(Q).players[0]
            .turn_cast_grants
            .unwrap()
            .next_sorcery_flash
    );
    g.restore(&checkpoint).unwrap();
    branch(&mut g, Action::AnnounceCast { card: first });
    pay_branch(&mut g);
    assert!(g.observe(P).players[0].turn_cast_grants.is_none());
    reject(&mut g, Action::AnnounceCast { card: second });
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
    reject(&mut g, Action::AnnounceCast { card: second });
}

#[test]
fn only_the_next_creature_spell_from_foreign_exile_gets_both_counters_and_protection() {
    let _rules = grants();
    let mut g = scenario(P);
    g.state.step = Step::Upkeep;
    let card = put(&mut g, Q, "Bear Cub", Zone::Exile);
    g.grant_exile_play_permission_with_expiry(
        P,
        g.object_ref(card),
        None,
        ExilePlayExpiry::WhileExiled,
    )
    .unwrap();
    let cast_exiled = Action::AnnounceExile { card };
    reject(&mut g, cast_exiled.clone());
    let grant_spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, grant_spell, None);
    act(&mut g, Action::Pass);
    let cancel = put(&mut g, Q, "Cancel", Zone::Hand);
    cast(&mut g, cancel, Some(Target::Spell(grant_spell)));
    settle(&mut g);
    grant(&mut g, "Shock");
    grant(&mut g, "Opt");
    let row = g.observe(Q).players[0].turn_cast_grants.unwrap();
    assert_eq!(row.next_uncounterable_creature_flash_counters, 2);
    assert!(row.next_sorcery_flash);
    for viewer in [P, Q] {
        let view = serde_json::to_value(g.observe(viewer)).unwrap();
        let grants = &view["players"][0]["turn_cast_grants"];
        assert_eq!(grants["next_uncounterable_creature_flash_counters"], 2);
        assert_eq!(grants["next_sorcery_flash"], true);
        assert_eq!(view["schema"], OBSERVATION_SCHEMA);
        // Schema 284 predates the two one-shot permissions.
        assert!(view["schema"].as_u64().unwrap() > 284);
    }
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(expired.observe(P).players[0].turn_cast_grants.is_none());
    branch(&mut g, cast_exiled);
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    pay_branch(&mut g);
    let view = g.observe(Q);
    let row = view.players[0].turn_cast_grants.unwrap();
    assert_eq!(row.next_uncounterable_creature_flash_counters, 0);
    assert!(row.next_sorcery_flash);
    assert_eq!(
        view.uncounterable_spell_ids,
        [g.state.stack.last().unwrap().id]
    );
    assert_eq!(view.cast_entry_counters.len(), 1);
    assert_eq!(view.cast_entry_counters[0].spell, g.object_ref(card));
    assert_eq!(view.cast_entry_counters[0].amount, 2);
    let later = put(&mut g, P, "Bear Cub", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: later });
    act(&mut g, Action::Pass);
    let counter = put(&mut g, Q, "Bone to Ash", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(card)));
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(card).controller, P);
    assert_eq!(stats(&g, card), (4, 4));
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 2);
    let view = g.observe(P);
    assert!(view.cast_entry_counters.is_empty() && view.uncounterable_spell_ids.is_empty());
    g.state.step = Step::Main1;
    cast(&mut g, later, None);
    assert!(g.observe(P).uncounterable_spell_ids.is_empty());
    settle(&mut g);
    assert_eq!(stats(&g, later), (2, 2));
}

#[test]
fn main_phase_cast_uses_only_the_casters_matching_grants() {
    let _rules = grants();
    let mut g = scenario(P);
    grant(&mut g, "Opt");
    grant(&mut g, "Shock");
    let spell = put(&mut g, P, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let grants = g.observe(P).players[0].turn_cast_grants.unwrap();
    assert!(!grants.next_sorcery_flash);
    assert_eq!(grants.next_uncounterable_creature_flash_counters, 1);
    let other = put(&mut g, Q, "Bear Cub", Zone::Hand);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: other });
    let flash = put(&mut g, Q, "Ambush Viper", Zone::Hand);
    cast(&mut g, flash, None);
    settle(&mut g);
    assert_eq!(g.counter_count(flash, CounterKind::PlusOne), 0);
    let creature = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, creature, None);
    settle(&mut g);
    assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 1);
    assert!(g.observe(P).players[0].turn_cast_grants.is_none());
}

#[test]
fn only_the_chosen_face_consumes_the_grant_and_a_bounced_spell_leaves_no_receipt() {
    let _rules = grants();
    let mut g = scenario(P);
    g.state.step = Step::Upkeep;
    grant(&mut g, "Opt");
    grant(&mut g, "Shock");
    let giant = put(&mut g, P, "Bonecrusher Giant", Zone::Hand);
    branch(&mut g, Action::AnnounceAdventure { card: giant });
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay_branch(&mut g);
    assert!(g.observe(P).uncounterable_spell_ids.is_empty());
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
    let grants = g.observe(P).players[0].turn_cast_grants.unwrap();
    assert!(grants.next_sorcery_flash);
    assert_eq!(grants.next_uncounterable_creature_flash_counters, 1);
    let split = put(&mut g, P, "Thrash // Threat", Zone::Hand);
    branch(
        &mut g,
        Action::AnnounceSplit {
            card: split,
            half: SplitHalf::Right,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    pay_branch(&mut g);
    let grants = g.observe(P).players[0].turn_cast_grants.unwrap();
    assert!(!grants.next_sorcery_flash);
    assert_eq!(grants.next_uncounterable_creature_flash_counters, 1);
    settle(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.counter_count(token, CounterKind::PlusOne), 0);
    branch(&mut g, Action::AnnounceExile { card: giant });
    pay_branch(&mut g);
    let spell = g.object_ref(giant);
    let view = g.observe(Q);
    assert_eq!(view.cast_entry_counters[0].spell, spell);
    assert!(view.players[0].turn_cast_grants.is_none());
    let bounce = put(&mut g, Q, "Unsubstantiate", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, bounce, Some(Target::Spell(giant)));
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Hand);
    let view = g.observe(P);
    assert!(view.cast_entry_counters.is_empty() && view.uncounterable_spell_ids.is_empty());
    reject(&mut g, Action::AnnounceCast { card: giant });
    g.state.step = Step::Main1;
    cast(&mut g, giant, None);
    assert_ne!(g.object_ref(giant), spell);
    assert!(g.observe(Q).uncounterable_spell_ids.is_empty());
    settle(&mut g);
    assert_eq!(g.counter_count(giant, CounterKind::PlusOne), 0);
}

#[test]
fn temporary_flash_checks_share_a_linear_budget_across_hand_faces() {
    let _rules = grants();
    for n in [4, 40, 171] {
        let mut g = scenario(P);
        grant(&mut g, "Opt");
        grant(&mut g, "Shock");
        g.state.step = Step::Upkeep;
        let mut cards = Vec::new();
        for _ in 0..n {
            for name in ["Divination", "Bear Cub", "Pacifism"] {
                cards.push((put(&mut g, P, name, Zone::Hand), name != "Pacifism"));
            }
        }
        Game::limit_next_legality_check(160 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &(id, expected) in &cards {
                    let card = g.state.objects[id as usize].card;
                    assert_eq!(g.cast_timing_granted(P, g.object_ref(id), card), expected);
                }
            });
        })
        .expect("one timing check per proposed face");
    }
}

#[test]
fn uncounterable_spell_projection_and_pruning_visit_the_stack_once() {
    for n in [4usize, 40, 171] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Divination", Zone::Hand);
        cast(&mut g, spell, None);
        let mut item = g.state.stack.pop().unwrap();
        for index in 1..=n {
            item.id = index as u64;
            g.state.stack.push(item.clone());
        }
        let mut expected = Vec::new();
        for id in (1..=2 * n as u64).rev().step_by(2) {
            g.mark_spell_uncounterable(id);
            if id <= n as u64 {
                expected.push(id);
            }
        }
        let mut copy = g.clone();
        Game::limit_next_legality_check(12 * n);
        let view = g.check_work(|| g.uncounterable_spell_ids_view());
        Game::limit_next_legality_check(12 * n);
        let pruned = g.check_work(|| copy.prune_uncounterable_spell_ids());
        assert_eq!((view, pruned), (Some(expected.clone()), Some(())), "n={n}");
        assert_eq!(
            copy.state
                .uncounterable_spell_ids
                .as_deref()
                .unwrap()
                .as_slice(),
            expected
        );
        assert_eq!(g.state.uncounterable_spell_ids.as_deref().unwrap().len(), n);
    }
}
