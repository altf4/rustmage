//! Existing target changes finish before the new spell copy is put on the stack.
use crate::{
    activation,
    flows::{cast_x, resolve, tokens},
    forks::{aim, branch},
    m14_black_red_damage_cards::flames,
    passes, pay_if_pending, pay_with,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library, Stack};
use rustmage_core::{cards::*, engine::*, rng::Rng};

fn ricochet(g: &mut Game, spell: CardId) {
    if g.actor() == Some(Q) {
        act(g, Action::Pass);
    }
    let card = put(g, P, "Wild Ricochet", Hand);
    cast(g, card, Some(Target::Spell(spell)));
    passes(g);
}

fn change(index: u32, target: Target) -> Action {
    Action::SetStackTarget { index, target }
}

#[test]
fn ricochet_copies_the_new_division_targets_and_retargets_the_copy_independently() {
    let mut g = scenario(Q);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, Q, "Rotting Mastodon", Battlefield));
    let wrong = put(&mut g, Q, "Forest", Battlefield);
    let spell = flames(&mut g, Q, &[(Target::Card(a), 2), (Target::Card(b), 1)]);
    ricochet(&mut g, spell);
    assert_eq!(g.state.pending, Pending::Retarget { player: P });
    assert!(g.observe(Q).actions.is_empty());
    reject(&mut g, change(2, Target::Card(c)));
    reject(&mut g, change(0, Target::Card(wrong)));
    let mut keep = g.clone();
    for _ in 0..2 {
        branch(&mut keep, Action::FinishStackTargets);
    }
    settle(&mut keep);
    assert_eq!(keep.object_view(a).damage, 4);
    assert_eq!(keep.object_view(b).damage, 2);

    branch(&mut g, change(0, Target::Card(c)));
    branch(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.pending, Pending::Retarget { player: P });
    reject(&mut g, Action::AllocateTargetAmount { amount: 1 });
    branch(&mut g, change(1, Target::Player(Q)));
    branch(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack.len(), 2);
    let original = &g.state.stack[0];
    let copy = &g.state.stack[1];
    assert_eq!((original.controller, original.is_copy), (Q, false));
    assert_eq!((copy.controller, copy.is_copy), (P, true));
    for (item, last) in [(original, Target::Card(b)), (copy, Target::Player(Q))] {
        let split = item.target_allocations.as_ref().unwrap();
        assert_eq!(
            (split[0].target.target, split[0].amount),
            (Target::Card(c), 2)
        );
        assert_eq!((split[1].target.target, split[1].amount), (last, 1));
    }
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Stack);
    assert_eq!(g.state.players[1].life, 19);
    assert_eq!(g.object_view(c).damage, 2);
    assert_eq!(g.object_view(b).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(a).damage, 0);
    assert_eq!(g.object_view(b).damage, 1);
    assert_eq!(g.object_view(c).damage, 4);
}

#[test]
fn ricochet_respects_modes_stale_bindings_x_and_sacrificed_power() {
    let mut g = scenario(Q);
    let spell = put(&mut g, Q, "Abrade", Hand);
    let stale = put(&mut g, P, "Bear Cub", Battlefield);
    let artifact = put(&mut g, Q, "Mind Stone", Battlefield);
    let target = put(&mut g, Q, "Hill Giant", Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseMode { mode: 0 });
    aim(&mut g, Target::Card(stale));
    pay(&mut g);
    g.move_object(stale, Exile);
    g.move_object(stale, Battlefield);
    ricochet(&mut g, spell);
    reject(&mut g, change(0, Target::Card(artifact)));
    branch(&mut g, Action::FinishStackTargets);
    reject(&mut g, Action::ChooseMode { mode: 1 });
    reject(&mut g, change(0, Target::Card(artifact)));
    let mut unchanged = g.clone();
    branch(&mut unchanged, Action::FinishStackTargets);
    settle(&mut unchanged);
    assert!(unchanged.on_battlefield(stale));
    branch(&mut g, change(0, Target::Card(target)));
    branch(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert!(g.on_battlefield(stale));
    assert_eq!(g.object_view(target).zone, Graveyard);

    for name in ["Fling", "Volcanic Geyser"] {
        let mut line = scenario(P);
        let original = put(&mut line, P, name, Hand);
        if name == "Fling" {
            let body = put(&mut line, P, "Hill Giant", Battlefield);
            act(&mut line, Action::AnnounceCast { card: original });
            aim(&mut line, Target::Player(Q));
            pay_with(&mut line, body);
            assert_eq!(line.object_view(body).zone, Graveyard);
        } else {
            cast_x(&mut line, original, 3, &[Target::Player(Q)]);
        }
        ricochet(&mut line, original);
        branch(&mut line, Action::FinishStackTargets);
        branch(&mut line, change(0, Target::Player(P)));
        branch(&mut line, Action::FinishStackTargets);
        if name == "Volcanic Geyser" {
            assert_eq!(line.state.stack[1].x, Some(3));
        }
        passes(&mut line);
        assert_eq!(
            (line.state.players[0].life, line.state.players[1].life),
            (17, 20)
        );
        settle(&mut line);
        assert_eq!(line.state.players[1].life, 17);
    }
}

fn elementals(g: &Game, n: usize) {
    let made = tokens(g, P, Card::from_catalogue_id(10915));
    assert_eq!(made.len(), n);
    for id in made {
        assert_eq!(stats(g, id), (1, 1));
        assert_eq!(g.object_view(id).colors, colors::RED);
        assert!(g.has_subtype(id, "Elemental"));
        assert!(!g.object_view(id).tapped);
    }
}

#[test]
fn untargeted_copies_skip_extra_costs_and_only_actual_casts_make_elementals() {
    let mut g = scenario(Q);
    put(&mut g, P, "Young Pyromancer", Battlefield);
    let guess = put(&mut g, Q, "Wild Guess", Hand);
    let discard = put(&mut g, Q, "Mountain", Hand);
    act(&mut g, Action::AnnounceCast { card: guess });
    pay_with(&mut g, discard);
    assert_eq!(g.object_view(discard).zone, Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    // Ricochet triggers Pyromancer immediately. The sorcery it copies does not.
    ricochet(&mut g, guess);
    elementals(&g, 1);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack[1].is_copy);
    assert_eq!(g.state.stack[1].controller, P);
    assert_eq!((g.hand_count(P), g.hand_count(Q)), (0, 0));
    passes(&mut g);
    assert_eq!((g.hand_count(P), g.hand_count(Q)), (2, 0));
    settle(&mut g);
    assert_eq!((g.hand_count(P), g.hand_count(Q)), (2, 2));
    elementals(&g, 1);

    let mut own = scenario(P);
    put(&mut own, P, "Young Pyromancer", Battlefield);
    let spell = put(&mut own, P, "Molten Birth", Hand);
    cast(&mut own, spell, None);
    passes(&mut own);
    elementals(&own, 1);
    ricochet(&mut own, spell);
    elementals(&own, 2);
    passes(&mut own);
    assert!(own.state.stack[1].is_copy);
    own.state.rng = Rng(0);
    passes(&mut own);
    elementals(&own, 4);
    assert_eq!(own.object_view(spell).zone, Stack);
    assert_eq!(own.hand_count(P), 0);
    own.state.rng = Rng(2);
    settle(&mut own);
    elementals(&own, 6);
    assert_eq!(own.object_view(spell).zone, Graveyard);
}

#[test]
fn pyromancer_sees_countered_spells_and_the_free_copies_actually_cast_by_chandra() {
    let mut g = scenario(P);
    let pyro = put(&mut g, P, "Young Pyromancer", Hand);
    let ricochet = put(&mut g, P, "Wild Ricochet", Hand);
    cast(&mut g, pyro, None);
    reject(&mut g, Action::AnnounceCast { card: ricochet });
    settle(&mut g);
    assert_eq!(stats(&g, pyro), (2, 1));
    let chandra = put(&mut g, P, "Chandra, Pyromaster", Hand);
    cast(&mut g, chandra, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);

    let mut countered = g.clone();
    let spell = put(&mut countered, P, "Shock", Hand);
    cast(&mut countered, spell, Some(Target::Player(Q)));
    act(&mut countered, Action::Pass);
    let cancel = put(&mut countered, Q, "Cancel", Hand);
    cast(&mut countered, cancel, Some(Target::Spell(spell)));
    passes(&mut countered);
    assert_eq!(countered.object_view(spell).zone, Graveyard);
    assert_eq!(countered.state.stack.len(), 1);
    countered.move_object(pyro, Exile);
    settle(&mut countered);
    elementals(&countered, 1);
    assert_eq!(countered.state.players[1].life, 20);

    g.add_counter(chandra, CounterKind::Loyalty, 3);
    let shock = put(&mut g, P, "Shock", Library);
    put(&mut g, P, "Divination", Library);
    act(&mut g, activation(chandra, 2));
    pay_if_pending(&mut g);
    passes(&mut g);
    let object = g.object_ref(shock);
    branch(&mut g, Action::ChooseEffectObject { object });
    let copies = g.observe(P).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 3);
    for object in copies {
        act(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        aim(&mut g, Target::Player(Q));
        pay_if_pending(&mut g);
    }
    resolve(&mut g);
    elementals(&g, 3);
    assert_eq!(g.state.players[1].life, 14);
    assert_eq!(g.object_view(shock).zone, Exile);
}
