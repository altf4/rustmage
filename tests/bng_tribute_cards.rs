//! Every Tribute body, with the decision before any ETB targets are known.
use crate::{
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn offer(g: &mut Game, name: &str) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, None);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    resolve(g);
    assert_eq!(g.actor(), Some(Q));
    let choice = g.observe(Q).entry_tribute.unwrap();
    assert_eq!(choice.entrant, Some(g.object_ref(id)));
    assert_eq!(choice.card.name(), name);
    id
}
fn refuse(g: &mut Game, name: &str) -> CardId {
    let id = offer(g, name);
    act(g, Action::ChooseEntryTribute { pay: false });
    assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    id
}

#[test]
fn paying_tribute_places_the_printed_amount_without_the_unpaid_trigger() {
    for (name, power, toughness, n, keywords) in [
        ("Ornitharch", 3, 3, 2, Keywords::FLYING),
        ("Siren of the Fanged Coast", 1, 1, 3, Keywords::FLYING),
        ("Shrike Harpy", 2, 2, 2, Keywords::FLYING),
        ("Flame-Wreathed Phoenix", 3, 3, 2, Keywords::FLYING),
        ("Oracle of Bones", 3, 1, 2, Keywords::HASTE),
        ("Pharagax Giant", 3, 3, 2, Keywords::NONE),
        ("Thunder Brute", 5, 5, 3, Keywords::TRAMPLE),
        ("Nessian Demolok", 3, 3, 3, Keywords::NONE),
        ("Nessian Wilds Ravager", 6, 6, 6, Keywords::NONE),
        ("Snake of the Golden Grove", 4, 4, 3, Keywords::NONE),
        ("Fanatic of Xenagos", 3, 3, 1, Keywords::TRAMPLE),
    ] {
        let mut g = scenario(P);
        put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        put(&mut g, Q, "Forest", Zone::Battlefield);
        put(&mut g, P, "Divination", Zone::Hand);
        let id = offer(&mut g, name);
        assert_eq!(g.observe(P).entry_tribute.unwrap().counters, n);
        branch(&mut g, Action::ChooseEntryTribute { pay: true });
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert!(
            g.state.stack.is_empty() && g.state.pending_triggers.is_empty(),
            "{name}"
        );
        assert_eq!(g.state.pending, Pending::Priority);
        assert_eq!(g.keywords(id), keywords, "{name}");
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), u64::from(n));
        assert!(g.put_counter_on_source_this_turn(g.object_ref(id), Q));
        assert_eq!(
            stats(&g, id),
            (power + i128::from(n), toughness + i128::from(n))
        );
        if name == "Flame-Wreathed Phoenix" {
            g.move_object(id, Zone::Graveyard);
            assert!(g.state.stack.is_empty() && g.state.pending_triggers.is_empty());
        }
    }
}

#[test]
fn unpaid_ornitharch_giant_and_snake_resolve_after_departure() {
    for (name, life, opponent, count) in [
        ("Ornitharch", 20, 20, 2),
        ("Pharagax Giant", 20, 15, 0),
        ("Snake of the Golden Grove", 24, 20, 0),
    ] {
        let mut g = scenario(P);
        put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
        let id = refuse(&mut g, name);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(id, Zone::Exile);
        settle(&mut g);
        assert_eq!(
            (g.state.players[0].life, g.state.players[1].life),
            (life, opponent)
        );
        let birds: Vec<_> = g
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.is_token() && o.zone == Zone::Battlefield)
            .collect();
        assert_eq!(birds.len(), count);
        for (id, bird) in birds {
            let id = id as CardId;
            assert_eq!(bird.controller, P);
            assert!(g.has_subtype(id, "Bird"));
            assert_eq!(g.object_view(id).colors, colors::WHITE);
            assert_eq!(stats(&g, id), (1, 1));
            assert!(g.keywords(id).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn brute_and_fanatic_grant_haste_only_to_the_entering_incarnation_until_cleanup() {
    for (name, base, bonus) in [("Thunder Brute", 5, 0), ("Fanatic of Xenagos", 3, 1)] {
        let mut g = scenario(P);
        let id = refuse(&mut g, name);
        assert_eq!(stats(&g, id), (base, base));
        assert!(!g.keywords(id).contains(Keywords::HASTE));
        let mut removed = g.clone();
        removed.move_object(id, Zone::Exile);
        settle(&mut removed);
        assert_eq!(removed.object_view(id).zone, Zone::Exile);
        settle(&mut g);
        assert!(
            g.keywords(id)
                .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
        );
        assert_eq!(stats(&g, id), (base + bonus, base + bonus));
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert!(!g.keywords(id).contains(Keywords::HASTE));
        assert_eq!(stats(&g, id), (base, base));
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn siren_can_target_itself_and_theft_outlives_its_source() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let siren = refuse(&mut g, "Siren of the Fanged Coast");
    reject(&mut g, target(land));
    assert!(g.legal_actions().contains(&target(siren)));
    aim(&mut g, Target::Card(bear));
    g.move_object(siren, Zone::Exile);
    settle(&mut g);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.object_view(bear).controller, P);
    assert_eq!(g.object_view(bear).owner, Q);
    g.move_object(bear, Zone::Exile);
    g.move_object(bear, Zone::Battlefield);
    assert_eq!(g.object_view(bear).controller, Q);
}

#[test]
fn the_harpy_targets_only_an_opponent_who_then_selects_a_creature() {
    let mut g = scenario(P);
    let cub = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let elf = put(&mut g, Q, "Llanowar Elves", Zone::Battlefield);
    let harpy = refuse(&mut g, "Shrike Harpy");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    resolve(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let sacrifice = |card| Action::Sacrifice {
        object: g.object_ref(card),
    };
    assert!(g.legal_actions().contains(&sacrifice(elf)));
    assert!(!g.legal_actions().contains(&sacrifice(harpy)));
    let selected = sacrifice(cub);
    branch(&mut g, selected);
    assert_eq!(g.object_view(cub).zone, Zone::Graveyard);
    assert_eq!(g.object_view(elf).zone, Zone::Battlefield);
    let mut shielded = scenario(P);
    put(&mut shielded, Q, "Leyline of Sanctity", Zone::Battlefield);
    refuse(&mut shielded, "Shrike Harpy");
    assert!(shielded.state.stack.is_empty());
}

#[test]
fn demolok_requires_a_noncreature_and_loses_a_reentered_target() {
    let mut g = scenario(P);
    let forest = put(&mut g, Q, "Forest", Zone::Battlefield);
    let artifact = put(&mut g, P, "Short Bow", Zone::Battlefield);
    let creature = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let beast = refuse(&mut g, "Nessian Demolok");
    reject(&mut g, target(beast));
    reject(&mut g, target(creature));
    assert!(g.legal_actions().contains(&target(artifact)));
    aim(&mut g, Target::Card(forest));
    let mut stale = g.clone();
    stale.move_object(forest, Zone::Exile);
    stale.move_object(forest, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(forest).zone, Zone::Battlefield);
    g.move_object(beast, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(forest).zone, Zone::Graveyard);
}

#[test]
fn wilds_ravager_targets_another_creature_before_its_optional_fight() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let hydra = refuse(&mut g, "Nessian Wilds Ravager");
    reject(&mut g, target(hydra));
    assert!(g.legal_actions().contains(&target(ally)));
    aim(&mut g, Target::Card(bear));
    let mut removed = g.clone();
    removed.move_object(hydra, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.object_view(bear).damage, 0);
    resolve(&mut g);
    for accept in [true, false] {
        let mut trial = g.clone();
        branch(&mut trial, Action::ChooseOptional { accept });
        assert_eq!(
            trial.object_view(bear).zone,
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(trial.object_view(hydra).damage, if accept { 2 } else { 0 });
    }
}

#[test]
fn phoenix_keeps_its_granted_trigger_across_turns_and_control_but_not_zone_changes() {
    let mut g = scenario(P);
    let phoenix = refuse(&mut g, "Flame-Wreathed Phoenix");
    assert!(!g.keywords(phoenix).contains(Keywords::HASTE));
    settle(&mut g);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert!(g.keywords(phoenix).contains(Keywords::HASTE));
    let mut exiled = g.clone();
    exiled.move_object(phoenix, Zone::Exile);
    assert!(exiled.state.pending_triggers.is_empty());
    g.change_controller(g.object_ref(phoenix), Q);
    // An actual death under the opponent's control grants them the trigger.
    g.state.active = P;
    g.state.priority = P;
    g.state.step = Step::Main1;
    g.state.pending = Pending::Priority;
    g.state.players[0].mana = [3; 6];
    let removal = put(&mut g, P, "Doom Blade", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(phoenix)));
    resolve(&mut g);
    assert_eq!(g.state.stack.last().unwrap().controller, Q);
    assert_eq!(g.object_view(phoenix).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(phoenix, Zone::Exile);
    stale.move_object(phoenix, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(phoenix).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(phoenix).zone, Zone::Hand);
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.hand_count(Q), 0);
    cast(&mut g, phoenix, None);
    resolve(&mut g);
    act(&mut g, Action::ChooseEntryTribute { pay: true });
    assert!(!g.keywords(phoenix).contains(Keywords::HASTE));
}

#[test]
fn oracle_offers_one_private_free_spell_even_after_it_leaves() {
    let mut g = scenario(P);
    let draw = put(&mut g, P, "Divination", Zone::Hand);
    let x = put(&mut g, P, "Silver Scrutiny", Zone::Hand);
    let permanent = put(&mut g, P, "Short Bow", Zone::Hand);
    let oracle = refuse(&mut g, "Oracle of Bones");
    assert!(g.keywords(oracle).contains(Keywords::HASTE));
    g.move_object(oracle, Zone::Exile);
    g.state.players[0].mana = [0; 6];
    resolve(&mut g);
    assert!(g.observe(Q).resolution_free_casts.is_none());
    let free = |g: &Game, id| Action::CastFreeDuringResolution {
        object: g.object_ref(id),
        face: CastFace::Normal,
    };
    let illegal = free(&g, permanent);
    reject(&mut g, illegal);
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.hand_count(P), 3);
    for (id, drawn) in [(draw, 2), (x, 0)] {
        let mut trial = g.clone();
        branch(&mut trial, free(&g, id));
        assert!(trial.x_choice().is_none());
        if trial.state.announcing.is_some() {
            pay(&mut trial);
        }
        let spell = trial.state.stack.last().unwrap();
        let cast = spell.cast.unwrap();
        assert_eq!(
            (cast.method, cast.origin, cast.payment),
            (CastMethod::Free, Zone::Hand, [0; 6])
        );
        if id == x {
            assert_eq!(spell.x, Some(0));
        }
        reject(&mut trial, free(&g, if id == x { draw } else { x }));
        act(&mut trial, Action::FinishResolutionCasts);
        settle(&mut trial);
        assert_eq!(trial.state.players[0].cards_drawn_this_turn, drawn);
        assert_eq!(trial.object_view(id).zone, Zone::Graveyard);
    }
}
