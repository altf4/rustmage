//! Paid halves and fused casts. Each case specifies the printed mana demand.
use crate::{flows::choose_targets, passes, support::*, target_card};
use Player::{P0 as P, P1 as Q};
use SplitHalf::{Both, Left, Right};
use Target::{Card as Object, Player as Seat};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

pub(super) fn split_action(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

/// The last slot provides exactly the generic mana. Check the spell's own
/// identity and targets before letting the scenario resolve or respond.
#[track_caller]
pub(super) fn paid_split(
    g: &mut Game,
    name: &str,
    half: SplitHalf,
    payment: Mana,
    targets: &[Target],
) -> CardId {
    let p = g.actor().unwrap();
    let card = put(g, p, name, Hand);
    g.state.players[p.index()].mana = payment;
    let action = split_action(card, half);
    assert!(g.legal_actions().contains(&action), "{name} {half:?}");
    act(g, action);
    choose_targets(g, targets);
    act(g, Action::PayCosts { payment });
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let item = g.state.stack.last().unwrap();
    assert_eq!(item.cast.unwrap().payment, payment);
    assert!(
        item.targets
            .iter()
            .map(|bound| bound.target)
            .eq(targets.iter().copied())
    );
    let (left, right) = name.split_once(" // ").unwrap();
    let (expected, face) = match half {
        Left => (left, CastFace::SplitLeft),
        Right => (right, CastFace::SplitRight),
        Both => (name, CastFace::Fused),
    };
    let spell = g.spell_characteristics().pop().unwrap();
    assert_eq!(spell.object, g.object_ref(card));
    assert_eq!(spell.physical_card.name(), name);
    assert_eq!((spell.name, spell.face), (expected, face));
    assert_eq!(
        spell.mana_value,
        payment.into_iter().map(u64::from).sum::<u64>()
    );
    let mut colors = 0;
    for (i, &symbols) in payment[..5].iter().enumerate() {
        if symbols != 0 {
            colors |= 1 << i;
        }
    }
    assert_eq!(spell.colors, colors, "{expected}");
    card
}

#[test]
fn profit_and_loss_modify_only_the_two_resolving_cohorts() {
    for (half, cost, ours, theirs) in [
        (Left, [1, 0, 0, 0, 0, 1], (3, 3), (2, 2)),
        (Right, [0, 0, 1, 0, 0, 2], (2, 2), (1, 1)),
        (Both, [1, 0, 1, 0, 0, 3], (3, 3), (1, 1)),
    ] {
        let mut g = scenario(Q);
        let ally = put(&mut g, Q, "Grizzly Bears", Battlefield);
        let foe = put(&mut g, P, "Grizzly Bears", Battlefield);
        let small = put(&mut g, P, "Llanowar Elves", Battlefield);
        paid_split(&mut g, "Profit // Loss", half, cost, &[]);
        settle(&mut g);
        assert_eq!(g.on_battlefield(small), half == Left);
        g.change_controller(g.object_ref(ally), P);
        g.change_controller(g.object_ref(foe), Q);
        assert_eq!(stats(&g, ally), ours);
        assert_eq!(stats(&g, foe), theirs);
        for p in [P, Q] {
            let late = put(&mut g, p, "Grizzly Bears", Battlefield);
            assert_eq!(stats(&g, late), (2, 2));
        }
        g.finish_cleanup();
        assert_eq!(stats(&g, ally), (2, 2));
        assert_eq!(stats(&g, foe), (2, 2));
    }
}

#[test]
fn protect_and_serve_can_combine_on_one_creature_or_resolve_on_one_survivor() {
    for (half, cost, expected) in [
        (Left, [1, 0, 0, 0, 0, 2], (5, 7)),
        (Right, [0, 1, 0, 0, 0, 1], (-3, 3)),
        (Both, [1, 1, 0, 0, 0, 3], (-1, 7)),
    ] {
        let mut g = scenario(P);
        let foe = put(&mut g, Q, "Hill Giant", Battlefield);
        let targets = [Object(foe); 2];
        paid_split(
            &mut g,
            "Protect // Serve",
            half,
            cost,
            &targets[..if half == Both { 2 } else { 1 }],
        );
        settle(&mut g);
        assert_eq!(stats(&g, foe), expected);
        g.finish_cleanup();
        assert_eq!(stats(&g, foe), (3, 3));
    }
    let mut g = scenario(P);
    let a = put(&mut g, P, "Hill Giant", Battlefield);
    let b = put(&mut g, Q, "Hill Giant", Battlefield);
    paid_split(
        &mut g,
        "Protect // Serve",
        Both,
        [1, 1, 0, 0, 0, 3],
        &[Object(a), Object(b)],
    );
    g.move_object(a, Hand);
    settle(&mut g);
    assert_eq!(stats(&g, b), (-3, 3));
}

#[test]
fn ready_and_willing_grant_their_abilities_even_if_stun_prevents_untapping() {
    for (half, cost) in [
        (Left, [1, 0, 0, 0, 1, 1]),
        (Right, [1, 0, 1, 0, 0, 1]),
        (Both, [2, 0, 1, 0, 1, 2]),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Grizzly Bears", Battlefield);
        let stunned = put(&mut g, P, "Hill Giant", Battlefield);
        let foe = put(&mut g, Q, "Grizzly Bears", Battlefield);
        for id in [ally, stunned, foe] {
            g.state.objects[id as usize].tapped = true;
        }
        g.add_counter(stunned, CounterKind::Stun, 1);
        if half == Both {
            let mut short = g.clone();
            let spell = put(&mut short, P, "Ready // Willing", Hand);
            short.state.players[0].mana = [1, 0, 1, 0, 1, 3];
            reject(&mut short, split_action(spell, Both));
        }
        paid_split(&mut g, "Ready // Willing", half, cost, &[]);
        settle(&mut g);
        assert_eq!(g.object_view(ally).tapped, half == Right);
        assert!(g.object_view(foe).tapped && g.object_view(stunned).tapped);
        assert_eq!(
            g.counter_count(stunned, CounterKind::Stun),
            u64::from(half == Right)
        );
        for id in [ally, stunned] {
            let keywords = g.keywords(id);
            assert_eq!(keywords.contains(Keywords::INDESTRUCTIBLE), half != Right);
            for key in [Keywords::LIFELINK, Keywords::DEATHTOUCH] {
                assert_eq!(keywords.contains(key), half != Left);
            }
        }
        let late = put(&mut g, P, "Grizzly Bears", Battlefield);
        for id in [foe, late] {
            assert_eq!(g.keywords(id), Keywords::NONE);
        }
        g.finish_cleanup();
        assert_eq!(g.keywords(ally), Keywords::NONE);
        assert_eq!(g.keywords(stunned), Keywords::NONE);
    }
}

#[test]
fn trouble_counts_its_own_target_after_toil_and_draw_limits() {
    for (half, cost, targets, limited, our_hand, their_hand, our_life, their_life, damage) in [
        (
            Left,
            [0, 0, 1, 0, 0, 2],
            &[Seat(Q)][..],
            false,
            0,
            3,
            20,
            18,
            0,
        ),
        (
            Right,
            [0, 0, 0, 1, 0, 2],
            &[Seat(Q)],
            false,
            0,
            1,
            20,
            19,
            1,
        ),
        (
            Both,
            [0, 0, 1, 1, 0, 4],
            &[Seat(Q), Seat(Q)],
            false,
            0,
            3,
            20,
            15,
            3,
        ),
        (
            Both,
            [0, 0, 1, 1, 0, 4],
            &[Seat(Q), Seat(Q)],
            true,
            0,
            2,
            20,
            16,
            2,
        ),
        (
            Both,
            [0, 0, 1, 1, 0, 4],
            &[Seat(P), Seat(Q)],
            false,
            2,
            1,
            18,
            19,
            1,
        ),
    ] {
        let mut g = scenario(P);
        put(&mut g, Q, "Mountain", Hand);
        let secret = put(&mut g, Q, "Shock", Library);
        if limited {
            let walker = put(&mut g, P, "Narset, Parter of Veils", Battlefield);
            g.add_counter(walker, CounterKind::Loyalty, 5);
        }
        paid_split(&mut g, "Toil // Trouble", half, cost, targets);
        settle(&mut g);
        assert_eq!((g.hand_count(P), g.hand_count(Q)), (our_hand, their_hand));
        assert_eq!(
            (g.state.players[0].life, g.state.players[1].life),
            (our_life, their_life)
        );
        assert_eq!(g.state.players[0].damage_received_this_turn, 0);
        assert_eq!(g.state.players[1].damage_received_this_turn, damage);
        assert!(g.observe(P).objects.iter().all(|o| o.id != secret));
        if their_hand > 1 {
            assert!(
                g.observe(Q)
                    .objects
                    .iter()
                    .any(|o| o.id == secret && o.zone == Hand)
            );
        }
    }
}

#[test]
fn turn_preserves_artifact_counters_and_modifiers_and_allows_a_later_grant() {
    let mut g = scenario(P);
    let target = put(&mut g, Q, "Ornithopter", Battlefield);
    g.add_counter(target, CounterKind::PlusOne, 1);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    cast(&mut g, growth, Some(Object(target)));
    settle(&mut g);
    paid_split(
        &mut g,
        "Turn // Burn",
        Left,
        [0, 1, 0, 0, 0, 2],
        &[Object(target)],
    );
    settle(&mut g);
    let view = g.object_view(target);
    assert_eq!(view.kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert_eq!(view.colors, colors::RED);
    assert!(view.has_subtype("Weird") && !view.has_subtype("Thopter"));
    assert_eq!(view.keywords, Keywords::NONE);
    assert_eq!((view.power, view.toughness), (4, 5));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    let will = put(&mut g, P, "Adamant Will", Hand);
    cast(&mut g, will, Some(Object(target)));
    settle(&mut g);
    assert!(g.keywords(target).contains(Keywords::INDESTRUCTIBLE));
    g.finish_cleanup();
    assert_eq!(stats(&g, target), (1, 3));
    assert!(g.object_view(target).has_subtype("Thopter"));
    assert_eq!(g.keywords(target), Keywords::FLYING);
}

#[test]
fn burn_hits_players_or_a_newly_vulnerable_weird_and_leaves_pending_triggers_intact() {
    let mut g = scenario(P);
    paid_split(
        &mut g,
        "Turn // Burn",
        Right,
        [0, 0, 0, 1, 0, 1],
        &[Seat(Q)],
    );
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);

    let mut g = scenario(P);
    let titan = put(&mut g, Q, "Ulamog, the Ceaseless Hunger", Battlefield);
    paid_split(
        &mut g,
        "Turn // Burn",
        Both,
        [0, 1, 0, 1, 0, 3],
        &[Object(titan), Object(titan)],
    );
    settle(&mut g);
    assert_eq!(g.object_view(titan).zone, Graveyard);

    let mut g = scenario(P);
    let elf = put(&mut g, P, "Elvish Visionary", Hand);
    cast(&mut g, elf, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    paid_split(
        &mut g,
        "Turn // Burn",
        Both,
        [0, 1, 0, 1, 0, 3],
        &[Object(elf), Seat(Q)],
    );
    settle(&mut g);
    assert!(g.object_view(elf).has_subtype("Weird"));
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn wear_and_tear_destroy_separate_types_and_a_single_shielded_dual_type_twice() {
    for (half, cost) in [
        (Left, [0, 0, 0, 1, 0, 1]),
        (Right, [1, 0, 0, 0, 0, 0]),
        (Both, [1, 0, 0, 1, 0, 1]),
    ] {
        let mut g = scenario(Q);
        let artifact = put(&mut g, Q, "Candy Trail", Battlefield);
        let enchantment = put(&mut g, P, "Omniscience", Battlefield);
        let targets = [Object(artifact), Object(enchantment)];
        let chosen = match half {
            Left => &targets[..1],
            Right => &targets[1..],
            Both => &targets[..],
        };
        paid_split(&mut g, "Wear // Tear", half, cost, chosen);
        if half == Both {
            let mut stale = g.clone();
            stale.move_object(artifact, Exile);
            stale.move_object(artifact, Battlefield);
            settle(&mut stale);
            assert!(stale.on_battlefield(artifact));
            assert_eq!(stale.object_view(enchantment).zone, Graveyard);
        }
        settle(&mut g);
        assert_eq!(g.on_battlefield(artifact), half == Right);
        assert_eq!(g.on_battlefield(enchantment), half == Left);

        let mut dual = scenario(P);
        let whip = put(&mut dual, Q, "Whip of Erebos", Battlefield);
        dual.add_counter(whip, CounterKind::Shield, 1);
        let targets = [Object(whip); 2];
        paid_split(
            &mut dual,
            "Wear // Tear",
            half,
            cost,
            &targets[..chosen.len()],
        );
        settle(&mut dual);
        assert_eq!(dual.on_battlefield(whip), half != Both);
        assert_eq!(dual.counter_count(whip, CounterKind::Shield), 0);
    }
}

#[test]
fn wear_and_tear_reject_reversed_roles() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Wear // Tear", Hand);
    let artifact = put(&mut g, Q, "Candy Trail", Battlefield);
    let enchantment = put(&mut g, Q, "Omniscience", Battlefield);
    act(&mut g, split_action(card, Both));
    reject(&mut g, target_card(enchantment));
    act(&mut g, target_card(artifact));
    reject(&mut g, target_card(artifact));
}
