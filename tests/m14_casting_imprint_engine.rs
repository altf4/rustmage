//! A linked activation fixes its X before payment and rechecks card identity
//! at resolution. A card copy is distinct from both the activation and its links.
use crate::{
    flows::advance,
    forks::{aim, branch},
    m14_casting_hand_engine::CHOOSE_INSTANT,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const IMPRINT: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[CHOOSE_INSTANT],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::ZERO),
        &[
            Instruction::ActivationXFromLinkedExileManaValue,
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    )],
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[(Card::HillGiant, &IMPRINT)])
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn free(object: ObjectRef) -> Action {
    Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    }
}

fn link(g: &mut Game, source: CardId, name: &str) -> ObjectRef {
    let card = put(g, P, name, Zone::Exile);
    let exiled = g.object_ref(card);
    g.link_exile_to_ability(g.object_ref(source), None, exiled);
    exiled
}

#[test]
fn duplicate_entries_sum_both_instants_and_cast_independent_copies_in_either_order() {
    let _rules = rules();
    let mut g = scenario(P);
    put(&mut g, P, "Panharmonicon", Zone::Battlefield);
    let [source, shock, draw] =
        ["Hill Giant", "Shock", "Think Twice"].map(|name| put(&mut g, P, name, Zone::Hand));
    cast(&mut g, source, None);
    for card in [shock, draw] {
        advance(&mut g, |game| {
            matches!(game.state.pending, Pending::EffectChoice { .. })
        });
        let choice = g.observe(P).effect_choice.unwrap();
        assert!(choice.optional);
        assert_eq!(choice.candidates.len(), if card == shock { 2 } else { 1 });
        assert!(g.observe(Q).effect_choice.is_none());
        let object = g.object_ref(card);
        branch(&mut g, Action::SelectResolutionExile { object });
    }
    let originals = [shock, draw].map(|card| g.object_ref(card));
    let links = g.observe(Q).linked_exile;
    assert_eq!(links.len(), 2);
    for (row, original) in links.iter().zip(originals) {
        assert_eq!((row.source, row.exiled), (g.object_ref(source), original));
    }
    reject(&mut g, activate(source));
    g.state.objects[source as usize].summoning_sick = false;
    g.state.players[0].mana = [0; 6];
    let lands = [(); 3].map(|_| {
        reject(&mut g, activate(source));
        put(&mut g, P, "Island", Zone::Battlefield)
    });
    branch(&mut g, activate(source));
    assert_eq!(g.observe(P).announcing.unwrap().x, Some(3));
    reject(&mut g, Action::ChooseX { value: 0 });
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    let id = g.observe(P).attempt.unwrap().attempt_id;
    let result = g
        .auto_pay_mana(P, g.revision(), id, &Default::default())
        .unwrap();
    assert!(
        matches!(
            result.status,
            AutoTapStatus::Paid | AutoTapStatus::Completed
        ),
        "{result:?}"
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert!(lands.into_iter().all(|land| g.object_view(land).tapped));
    assert!(g.object_view(source).tapped);
    assert_eq!(g.state.stack.last().unwrap().x, Some(3));
    g.move_object(source, Zone::Hand);
    passes(&mut g);
    let offer = g.observe(P).resolution_free_casts.unwrap();
    assert_eq!(offer.casts_remaining, None);
    assert_eq!(offer.remaining.len(), 2);
    assert_eq!(
        offer.remaining,
        g.observe(Q).resolution_free_casts.unwrap().remaining
    );
    for (&copy, original) in offer.remaining.iter().zip(originals) {
        reject(&mut g, free(original));
        assert_ne!(copy.card, original.card);
        assert_eq!(
            g.object_view(copy.card).card,
            g.object_view(original.card).card
        );
    }
    for order in [&[][..], &[0usize], &[1], &[0, 1], &[1, 0]] {
        let mut child = g.clone();
        for &index in order {
            let action = free(offer.remaining[index]);
            branch(&mut child, action.clone());
            if index == 0 {
                aim(&mut child, Target::Player(Q));
            }
            if child.state.announcing.is_some() {
                pay(&mut child);
            }
            let cast = child.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(
                (cast.origin, cast.method, cast.payment),
                (Zone::Exile, CastMethod::Free, [0; 6])
            );
            reject(&mut child, action);
        }
        if matches!(child.state.pending, Pending::ResolutionCasts { .. }) {
            branch(&mut child, Action::FinishResolutionCasts);
        }
        assert_eq!(child.state.stack.len(), order.len());
        settle(&mut child);
        assert_eq!(
            child.state.players[1].life,
            if order.contains(&0) { 18 } else { 20 }
        );
        assert_eq!(
            child.state.players[0].cards_drawn_this_turn,
            if order.contains(&1) { 1 } else { 0 }
        );
        for (&copy, original) in offer.remaining.iter().zip(originals) {
            assert_eq!(child.object_ref(original.card), original);
            assert_eq!(child.object_view(original.card).zone, Zone::Exile);
            assert_ne!(child.object_ref(copy.card), copy);
        }
    }
}

#[test]
fn declined_or_stale_links_fix_zero_and_leave_no_copy_offer() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Hill Giant", Zone::Hand);
    let card = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, source, None);
    advance(&mut g, |game| {
        matches!(game.state.pending, Pending::EffectChoice { .. })
    });
    for accepted in [false, true] {
        let mut child = g.clone();
        if accepted {
            let object = child.object_ref(card);
            branch(&mut child, Action::SelectResolutionExile { object });
            let old = child.object_ref(card);
            child.move_object(card, Zone::Hand);
            child.move_object(card, Zone::Exile);
            assert_ne!(child.object_ref(card), old);
        } else {
            branch(&mut child, Action::DeclineEffectPayment);
            assert_eq!(child.object_view(card).zone, Zone::Hand);
        }
        child.state.objects[source as usize].summoning_sick = false;
        child.state.players[0].mana = [0; 6];
        branch(&mut child, activate(source));
        reject(&mut child, Action::ChooseX { value: 1 });
        if child.state.announcing.is_some() {
            pay(&mut child);
        }
        assert!(child.object_view(source).tapped);
        assert_eq!(child.state.stack.last().unwrap().x, Some(0));
        passes(&mut child);
        assert_eq!(child.state.pending, Pending::Priority);
        assert!(child.observe(P).resolution_free_casts.is_none());
    }
}

#[test]
fn split_mana_value_is_fixed_before_reductions_but_copy_faces_are_chosen_later() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Hill Giant", Zone::Hand);
    let split = put(&mut g, P, "Thrash // Threat", Zone::Hand);
    put(&mut g, P, "Training Grounds", Zone::Battlefield);
    put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut g, source, None);
    advance(&mut g, |game| {
        matches!(game.state.pending, Pending::EffectChoice { .. })
    });
    let object = g.object_ref(split);
    branch(&mut g, Action::SelectResolutionExile { object });
    let original = g.object_ref(split);
    g.state.objects[source as usize].summoning_sick = false;
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, activate(source));
    let payment = [0, 0, 0, 0, 0, 4];
    g.state.players[0].mana = payment;
    branch(&mut g, activate(source));
    assert_eq!(g.observe(P).announcing.unwrap().x, Some(6));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    branch(&mut g, Action::PayCosts { payment });
    passes(&mut g);
    let copy = g.observe(P).resolution_free_casts.unwrap().remaining[0];
    reject(&mut g, free(copy));
    let cast = |face| Action::CastExiledDuringResolution { object: copy, face };
    assert!(g.legal_actions().contains(&cast(CastFace::SplitLeft)));
    branch(&mut g, cast(CastFace::SplitRight));
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().face,
        CastFace::SplitRight
    );
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        branch(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    assert_eq!(g.object_ref(split), original);
}

#[test]
fn copied_activation_keeps_its_paid_sum_but_each_resolution_sees_only_live_links() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let engine = put(&mut g, P, "Lithoform Engine", Zone::Battlefield);
    let shock = link(&mut g, source, "Shock");
    let draw = link(&mut g, source, "Think Twice");
    branch(&mut g, activate(source));
    pay(&mut g);
    let original = g.state.stack.last().unwrap().id;
    branch(&mut g, activate(engine));
    aim(&mut g, Target::Stack(original));
    pay(&mut g);
    g.move_object(draw.card, Zone::Graveyard);
    g.move_object(draw.card, Zone::Exile);
    passes(&mut g);
    if g.legal_actions().contains(&Action::FinishStackTargets) {
        branch(&mut g, Action::FinishStackTargets);
    }
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.x, Some(3));
    passes(&mut g);
    let remaining = g.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(remaining.len(), 1);
    assert_eq!(
        g.object_view(remaining[0].card).card,
        g.object_view(shock.card).card
    );
    branch(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.state.stack.last().unwrap().x, Some(3));
    g.move_object(shock.card, Zone::Hand);
    passes(&mut g);
    assert!(g.observe(P).resolution_free_casts.is_none());
    assert!(g.state.stack.is_empty());
}

#[test]
fn retained_activation_uses_its_old_origin_for_both_funding_and_copies() {
    let _rules = rules();
    let mut g = scenario(P);
    let id = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let source = g.object_ref(id);
    let draw = link(&mut g, id, "Think Twice");
    let packet = g.activation_packet(P, id, 0);
    g.apply_source_copy_retaining_activation(
        &packet,
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::Permanent,
        Some(temporary_copy::RetainedActivationOrigin {
            ability_origin: None,
        }),
    );
    let origin = g.copy_ability_origin(source);
    assert!(origin.is_some());
    let other = put(&mut g, P, "Shock", Zone::Exile);
    g.link_exile_to_ability(source, origin, g.object_ref(other));
    g.link_exile_with_cohort(source, None, Some(0), g.object_ref(other));
    let action = Action::AnnounceRetainedCopyAbility { source };
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, action.clone());
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    branch(&mut g, action);
    assert_eq!(g.observe(P).announcing.unwrap().x, Some(2));
    pay(&mut g);
    g.move_object(id, Zone::Graveyard);
    passes(&mut g);
    let copies = g.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 1);
    assert_eq!(
        g.object_view(copies[0].card).card,
        g.object_view(draw.card).card
    );
    branch(&mut g, free(copies[0]));
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        branch(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.object_ref(draw.card), draw);
}

#[test]
fn linked_activation_totals_index_exact_origins_and_acquisitions_once_per_visit() {
    let _rules = rules();
    for n in [4usize, 40, 171] {
        let mut g = scenario(P);
        let mut sources = Vec::new();
        for _ in 0..n {
            let source = put(&mut g, P, "Hill Giant", Zone::Battlefield);
            link(&mut g, source, "Shock");
            let hidden = link(&mut g, source, "Shock");
            g.remember_face_down_exile(hidden, 0, None);
            let source = g.object_ref(source);
            sources.push(source);
            for (origin, cohort, name) in [
                (Some(0), None, "Think Twice"),
                (None, Some(0), "Thrash // Threat"),
                (Some(u64::MAX), Some(u64::MAX), "Shock"),
            ] {
                let card = put(&mut g, P, name, Zone::Exile);
                g.link_exile_with_cohort(source, origin, cohort, g.object_ref(card));
            }
        }
        Game::limit_next_legality_check(64 * n);
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &source in &sources {
                    assert_eq!(g.linked_activation_x(source, None, None), 1);
                    assert_eq!(g.linked_activation_x(source, Some(0), None), 2);
                    assert_eq!(g.linked_activation_x(source, None, Some(0)), 6);
                    assert_eq!(g.linked_activation_x(source, Some(0), Some(0)), 0);
                    assert_eq!(
                        g.linked_activation_x(source, Some(u64::MAX), Some(u64::MAX)),
                        1
                    );
                }
            })
        })
        .expect("one lookup per activation after a single index of live links");
    }
}
