//! Timing along a fused spell, from creature entry to choices during resolution.
use crate::{
    dgm_split_effects_cards::paid_split,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use SplitHalf::{Both, Left, Right};
use Target::{Card as Object, Player as Seat};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

const ARMED: &str = "Armed // Dangerous";
const BECK: &str = "Beck // Call";
const BREAKING: &str = "Breaking // Entering";
const CATCH: &str = "Catch // Release";

#[test]
fn well_counts_the_centaur_and_all_its_replacements_in_one_life_gain() {
    for (half, cost, doubled, tokens, life) in [
        (Left, [0, 0, 0, 0, 1, 3], false, 1, 20),
        (Right, [1, 0, 0, 0, 0, 0], false, 0, 22),
        (Both, [1, 0, 0, 0, 1, 3], false, 1, 24),
        (Both, [1, 0, 0, 0, 1, 3], true, 2, 26),
    ] {
        let mut g = scenario(Q);
        put(&mut g, P, "Hill Giant", Battlefield);
        if doubled {
            put(&mut g, Q, "Doubling Season", Battlefield);
        }
        paid_split(&mut g, "Alive // Well", half, cost, &[]);
        put(&mut g, Q, "Bear Cub", Battlefield);
        settle(&mut g);
        assert_eq!(g.state.players[0].life, 20);
        assert_eq!(g.state.players[1].life, life);
        assert_eq!(
            g.state.players[1].life_gain_events_this_turn,
            u64::from(half != Left)
        );
        assert_eq!(g.controlled_token_ids(Q).count(), tokens);
        for id in g.controlled_token_ids(Q) {
            let v = g.object_view(id);
            assert!(v.has_subtype("Centaur"));
            assert_eq!((v.power, v.toughness, v.colors), (3, 3, colors::GREEN));
            assert_eq!(v.kinds, CREATURE_KIND);
            assert_eq!(v.keywords, Keywords::NONE);
        }
    }
}

#[test]
fn armed_grants_double_strike_and_dangerous_requires_only_able_blockers() {
    for (half, cost) in [
        (Left, [0, 0, 0, 1, 0, 1]),
        (Right, [0, 0, 0, 0, 1, 3]),
        (Both, [0, 0, 0, 1, 1, 4]),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Grizzly Bears", Battlefield);
        let blockers = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, Q, name, Battlefield));
        let tapped = put(&mut g, Q, "Hill Giant", Battlefield);
        g.state.objects[tapped as usize].tapped = true;
        let taxed = put(&mut g, Q, "Qal Sisma Behemoth", Battlefield);
        let targets = [Object(attacker); 2];
        paid_split(
            &mut g,
            ARMED,
            half,
            cost,
            &targets[..if half == Both { 2 } else { 1 }],
        );
        settle(&mut g);
        assert_eq!(
            stats(&g, attacker),
            if half == Right { (2, 2) } else { (3, 3) }
        );
        assert_eq!(
            g.keywords(attacker).contains(Keywords::DOUBLE_STRIKE),
            half != Right
        );
        let mut expired = g.clone();
        expired.finish_cleanup();
        assert_eq!(stats(&expired, attacker), (2, 2));
        assert_eq!(expired.keywords(attacker), Keywords::NONE);
        assert!(expired.observe(P).all_blockers_required.is_empty());
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        g.state.players[1].mana = [0, 0, 0, 0, 0, 2];
        reject(
            &mut g,
            Action::Block {
                blocker: tapped,
                attacker,
            },
        );
        if half != Left {
            for blocker in blockers {
                reject(&mut g, Action::FinishBlockers);
                act(&mut g, Action::Block { blocker, attacker });
            }
            assert!(g.legal_actions().contains(&Action::Block {
                blocker: taxed,
                attacker
            }));
        }
        act(&mut g, Action::FinishBlockers);
        assert!(g.observe(Q).block_payment.is_none());
    }
}

#[test]
fn fused_dangerous_requires_fliers_to_block_the_second_target() {
    let mut g = scenario(P);
    let armed = put(&mut g, P, "Bear Cub", Battlefield);
    let lure = put(&mut g, P, "Suntail Hawk", Battlefield);
    let ground = put(&mut g, Q, "Hill Giant", Battlefield);
    let flying = put(&mut g, Q, "Suntail Hawk", Battlefield);
    paid_split(
        &mut g,
        ARMED,
        Both,
        [0, 0, 0, 1, 1, 4],
        &[Object(armed), Object(lure)],
    );
    settle(&mut g);
    assert_eq!(stats(&g, armed), (3, 3));
    assert_eq!(stats(&g, lure), (1, 1));
    assert!(g.keywords(armed).contains(Keywords::DOUBLE_STRIKE));
    assert!(!g.keywords(lure).contains(Keywords::DOUBLE_STRIKE));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [armed, lure] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            blocker: ground,
            attacker: lure,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    branch(
        &mut g,
        Action::Block {
            blocker: flying,
            attacker: lure,
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn call_creates_four_birds_and_only_fused_beck_offers_four_independent_draws() {
    for (half, cost) in [(Right, [1, 1, 0, 0, 0, 4]), (Both, [1, 2, 0, 0, 1, 4])] {
        let mut g = scenario(P);
        let source = paid_split(&mut g, BECK, half, cost, &[]);
        passes(&mut g);
        assert_eq!(g.object_view(source).zone, Graveyard);
        advance(&mut g, |g| g.state.pending == Pending::Priority);
        assert_eq!(g.controlled_token_ids(P).count(), 4);
        for id in g.controlled_token_ids(P) {
            let v = g.object_view(id);
            assert!(v.has_subtype("Bird"));
            assert_eq!(v.kinds, CREATURE_KIND);
            assert_eq!((v.power, v.toughness, v.colors), (1, 1, colors::WHITE));
            assert_eq!(v.keywords, Keywords::FLYING);
            let triggers = g
                .state
                .stack
                .iter()
                .filter(|s| s.entering_object == Some(v.reference))
                .count();
            assert_eq!(triggers, usize::from(half == Both));
        }
        if half == Both {
            assert_eq!(g.state.stack.len(), 4);
            for accept in [false, true, false, true] {
                passes(&mut g);
                assert_eq!(g.actor(), Some(P));
                branch(&mut g, Action::ChooseOptional { accept });
            }
        }
        settle(&mut g);
        assert_eq!(g.hand_count(P), if half == Both { 2 } else { 0 });
        assert_eq!(g.hand_count(Q), 0);
    }
}

#[test]
fn multiple_becks_watch_either_seat_only_for_this_turn() {
    let mut g = scenario(Q);
    for _ in 0..2 {
        paid_split(&mut g, BECK, Left, [0, 1, 0, 0, 1, 0], &[]);
        settle(&mut g);
    }
    let land = put(&mut g, P, "Forest", Hand);
    g.move_object(land, Battlefield);
    assert!(g.state.pending_triggers.is_empty());
    for player in [P, Q] {
        let entrant = put(&mut g, player, "Bear Cub", Hand);
        g.move_object(entrant, Battlefield);
        g.prepare_triggers();
        advance(&mut g, |g| g.state.pending == Pending::Priority);
        assert_eq!(g.state.stack.len(), 2);
        for accept in [true, false] {
            passes(&mut g);
            assert_eq!(g.actor(), Some(Q));
            act(&mut g, Action::ChooseOptional { accept });
        }
    }
    assert_eq!(g.hand_count(Q), 2);
    assert_eq!(g.hand_count(P), 0);
    g.finish_cleanup();
    let late = put(&mut g, P, "Hill Giant", Hand);
    g.move_object(late, Battlefield);
    assert!(g.state.pending_triggers.is_empty());
}

#[test]
fn breaking_mills_eight_before_entering_can_choose_the_opponents_newly_milled_card() {
    for (half, cost) in [(Left, [0, 1, 1, 0, 0, 0]), (Both, [0, 1, 2, 1, 0, 4])] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Bear Cub", Battlefield);
        let card = put(&mut g, Q, "Hill Giant", Library);
        let shield = put(&mut g, Q, "Lazotep Plating", Hand);
        paid_split(&mut g, BREAKING, half, cost, &[Seat(Q)]);
        if half == Both {
            let mut illegal = g.clone();
            let waiting = put(&mut illegal, P, "Serra Angel", Graveyard);
            act(&mut illegal, Action::Pass);
            cast(&mut illegal, shield, None);
            settle(&mut illegal);
            assert_eq!(illegal.object_view(waiting).zone, Graveyard);
            assert_eq!(illegal.object_view(card).zone, Library);
            assert_eq!(illegal.state.players[1].library.len(), 9);
        }
        passes(&mut g);
        assert_eq!(g.state.players[1].library.len(), 1);
        assert_eq!(g.state.players[0].library.len(), 8);
        assert_eq!(g.object_view(card).zone, Graveyard);
        if half == Both {
            assert_eq!(g.actor(), Some(P));
            reject(&mut g, Action::FinishGraveyardReturn);
            let object = g.object_ref(card);
            branch(&mut g, Action::SelectGraveyardReturn { object });
            let v = g.object_view(card);
            assert_eq!((v.zone, v.owner, v.controller), (Battlefield, Q, P));
            assert!(v.keywords.contains(Keywords::HASTE));
            assert!(!g.keywords(ally).contains(Keywords::HASTE));
            g.finish_cleanup();
            assert!(!g.keywords(card).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn entering_needs_no_targets_and_can_choose_either_graveyard_on_resolution() {
    let mut g = scenario(P);
    let spell = paid_split(&mut g, BREAKING, Right, [0, 0, 1, 1, 0, 4], &[]);
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.object_view(spell).zone, Graveyard);
    let land = put(&mut g, P, "Forest", Graveyard);
    let choices = [P, Q].map(|p| put(&mut g, p, "Bear Cub", Graveyard));
    passes(&mut g);
    let object = g.object_ref(land);
    reject(&mut g, Action::SelectGraveyardReturn { object });
    for card in choices {
        let mut selected = g.clone();
        let object = g.object_ref(card);
        act(&mut selected, Action::SelectGraveyardReturn { object });
        settle(&mut selected);
        assert_eq!(selected.object_view(card).controller, P);
        assert!(selected.keywords(card).contains(Keywords::HASTE));
        selected.move_object(card, Exile);
        selected.move_object(card, Battlefield);
        assert!(!selected.keywords(card).contains(Keywords::HASTE));
    }
}

#[test]
fn catch_accepts_own_or_untapped_permanents_and_untaps_only_once() {
    for (owner, name, tapped, stun) in [
        (P, "Forest", true, false),
        (Q, "Hill Giant", false, false),
        (Q, "Ornithopter", true, true),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, owner, name, Battlefield);
        g.state.objects[id as usize].tapped = tapped;
        if stun {
            g.add_counter(id, CounterKind::Stun, 1);
        }
        paid_split(&mut g, CATCH, Left, [0, 1, 0, 1, 0, 1], &[Object(id)]);
        settle(&mut g);
        let v = g.object_view(id);
        assert_eq!(v.controller, P);
        assert_eq!(v.tapped, stun);
        assert_eq!(g.counter_count(id, CounterKind::Stun), 0);
        assert!(v.keywords.contains(Keywords::HASTE));
        g.finish_cleanup();
        assert_eq!(g.object_view(id).controller, owner);
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}

#[test]
fn release_chooses_maximum_distinct_sacrifices_in_turn_order_before_any_leave() {
    let mut g = scenario(Q);
    let artifact = put(&mut g, Q, "Ornithopter", Battlefield);
    let creature = put(&mut g, Q, "Grizzly Bears", Battlefield);
    let spare = put(&mut g, Q, "Bear Cub", Battlefield);
    let enchantment = put(&mut g, Q, "Glorious Anthem", Battlefield);
    let land = put(&mut g, Q, "Island", Battlefield);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let other = put(&mut g, P, "Forest", Battlefield);
    paid_split(&mut g, CATCH, Right, [1, 0, 0, 1, 0, 4], &[]);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.observe(P).effect_choice.unwrap().required, [1, 5]);
    let chosen = [creature, artifact, land, walker, enchantment];
    for id in chosen {
        let object = g.object_ref(id);
        act(&mut g, Action::Sacrifice { object });
        if id == creature {
            for wrong in [creature, spare] {
                let object = g.object_ref(wrong);
                reject(&mut g, Action::Sacrifice { object });
            }
        }
    }
    assert_eq!(g.actor(), Some(P));
    assert!(chosen.iter().all(|&id| g.on_battlefield(id)));
    assert_eq!(
        g.observe(P).effect_choice.unwrap().selected[1],
        chosen.map(|id| g.object_ref(id))
    );
    let object = g.object_ref(other);
    branch(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    for id in chosen.into_iter().chain([other]) {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    assert!(g.on_battlefield(spare));
}

#[test]
fn caught_permanent_can_be_released_and_an_illegal_target_stops_both_halves() {
    let mut g = scenario(P);
    let stolen = put(&mut g, Q, "Hill Giant", Battlefield);
    g.state.objects[stolen as usize].tapped = true;
    let saved = put(&mut g, P, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Grizzly Bears", Battlefield);
    paid_split(&mut g, CATCH, Both, [1, 1, 0, 2, 0, 5], &[Object(stolen)]);
    let mut missing = g.clone();
    missing.move_object(stolen, Hand);
    settle(&mut missing);
    assert!(missing.on_battlefield(saved) && missing.on_battlefield(other));
    passes(&mut g);
    let v = g.object_view(stolen);
    assert_eq!(v.controller, P);
    assert!(!v.tapped && v.keywords.contains(Keywords::HASTE));
    for (player, id) in [(P, stolen), (Q, other)] {
        assert_eq!(g.actor(), Some(player));
        let object = g.object_ref(id);
        branch(&mut g, Action::Sacrifice { object });
    }
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Graveyard);
    assert_eq!(g.object_view(stolen).owner, Q);
    assert_eq!(g.object_view(other).zone, Graveyard);
    assert!(g.on_battlefield(saved));
}
