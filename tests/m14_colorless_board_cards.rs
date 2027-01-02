use crate::{
    activation,
    flows::{advance, choose_targets},
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn forge_protects_itself_a_land_and_lethally_damaged_artifacts_until_exiled() {
    let mut g = scenario(P);
    let forge = put(&mut g, P, "Darksteel Forge", Battlefield);
    let land = put(&mut g, P, "Great Furnace", Battlefield);
    let ours = put(&mut g, P, "Sliver Construct", Battlefield);
    let theirs = put(&mut g, Q, "Sliver Construct", Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Battlefield);
    for id in [forge, land, ours] {
        assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    for id in [theirs, bear] {
        assert!(!g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    for id in [forge, land] {
        let smash = put(&mut g, P, "Shatter", Hand);
        cast(&mut g, smash, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Battlefield);
    }
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(ours)));
    settle(&mut g);
    assert_eq!(g.object_view(ours).damage, 2);
    let revoke = put(&mut g, P, "Revoke Existence", Hand);
    cast(&mut g, revoke, Some(Target::Card(forge)));
    settle(&mut g);
    assert_eq!(g.object_view(forge).zone, Exile);
    assert_eq!(g.object_view(ours).zone, Graveyard);
    assert!(!g.keywords(land).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn bomb_uses_its_last_charge_total_across_both_sides_and_excludes_lands() {
    for charges in 0..=2 {
        let mut g = scenario(P);
        let bomb = put(&mut g, P, "Ratchet Bomb", Hand);
        cast(&mut g, bomb, None);
        settle(&mut g);
        assert_eq!(g.counter_count(bomb, CounterKind::Charge), 0);
        let land = put(&mut g, P, "Great Furnace", Battlefield);
        let body = put(&mut g, P, "Ornithopter", Battlefield);
        let one = put(&mut g, Q, "Llanowar Elves", Battlefield);
        let two = put(&mut g, P, "Grizzly Bears", Battlefield);
        let other = put(&mut g, Q, "Bear Cub", Battlefield);
        let coil = put(&mut g, Q, "Stonecoil Serpent", Battlefield);
        g.add_counter(coil, CounterKind::PlusOne, 3);
        for i in 0..charges {
            branch(&mut g, activation(bomb, 0));
            crate::pay_if_pending(&mut g);
            settle(&mut g);
            assert!(g.object_view(bomb).tapped);
            assert_eq!(g.counter_count(bomb, CounterKind::Charge), i + 1);
            reject(&mut g, activation(bomb, 1));
            g.state.objects[bomb as usize].tapped = false;
        }
        branch(&mut g, activation(bomb, 1));
        crate::pay_if_pending(&mut g);
        assert_eq!(g.object_view(bomb).zone, Graveyard);
        assert_eq!(g.counter_count(bomb, CounterKind::Charge), 0);
        settle(&mut g);
        for (card, mv) in [(body, 0), (coil, 0), (one, 1), (two, 2), (other, 2)] {
            assert_eq!(
                g.object_view(card).zone,
                if mv == charges {
                    Graveyard
                } else {
                    Battlefield
                }
            );
        }
        assert_eq!(g.object_view(land).zone, Battlefield);
    }
}

#[test]
fn door_counts_kindred_and_changeling_casts_even_when_the_spell_is_countered() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let door = put(&mut g, p, "Door of Destinies", Hand);
        let goblin = put(&mut g, p, "Raging Goblin", Battlefield);
        let enemy = put(&mut g, p.other(), "Raging Goblin", Battlefield);
        let bear = put(&mut g, p, "Bear Cub", Battlefield);
        cast(&mut g, door, None);
        passes(&mut g);
        branch(
            &mut g,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::CreatureType(CreatureType::from_name("Goblin").unwrap()),
            },
        );
        settle(&mut g);
        assert_eq!(stats(&g, goblin), (1, 1));
        let instant = put(&mut g, p, "Tarfire", Hand);
        cast(&mut g, instant, Some(Target::Player(p.other())));
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(g.counter_count(door, CounterKind::Charge), 1);
        assert_eq!(stats(&g, goblin), (2, 2));
        assert_eq!(g.state.players[p.other().index()].life, 20);
        settle(&mut g);

        let mimic = put(&mut g, p, "Universal Automaton", Hand);
        cast(&mut g, mimic, None);
        settle(&mut g);
        assert_eq!(stats(&g, mimic), (3, 3));
        let next = put(&mut g, p, "Raging Goblin", Hand);
        let cancel = put(&mut g, p.other(), "Cancel", Hand);
        cast(&mut g, next, None);
        act(&mut g, Action::Pass);
        cast(&mut g, cancel, Some(Target::Spell(next)));
        settle(&mut g);
        assert_eq!(g.object_view(next).zone, Graveyard);
        assert_eq!(g.counter_count(door, CounterKind::Charge), 3);
        assert_eq!(stats(&g, mimic), (4, 4));
        assert_eq!(stats(&g, goblin), (4, 4));
        assert_eq!(stats(&g, bear), (2, 2));
        assert_eq!(stats(&g, enemy), (1, 1));
        g.move_object(door, Exile);
        assert_eq!(stats(&g, mimic), (1, 1));
    }
}

#[test]
fn guardian_checks_the_defended_object_and_keeps_the_change_only_this_incarnation() {
    let mut g = scenario(P);
    let guardian = put(&mut g, Q, "Guardian of the Ages", Battlefield);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let siege = put(&mut g, P, "Invasion of Ravnica", Battlefield);
    g.add_counter(siege, CounterKind::Defense, 4);
    g.set_battle_protector(g.object_ref(siege), Q);
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Battlefield));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    let mut battle = g.clone();
    let defender = g.object_ref(siege);
    branch(&mut battle, Action::AttackBattle { card: a, defender });
    act(&mut battle, Action::FinishAttackers);
    assert!(battle.state.stack.is_empty());
    assert!(battle.keywords(guardian).contains(Keywords::DEFENDER));

    let defender = g.object_ref(walker);
    branch(&mut g, Action::AttackPlaneswalker { card: a, defender });
    act(&mut g, Action::Attack { card: b });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert!(!g.keywords(guardian).contains(Keywords::DEFENDER));
    assert!(g.keywords(guardian).contains(Keywords::TRAMPLE));
    settle(&mut g);
    g.finish_cleanup();
    assert!(g.keywords(guardian).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(guardian).contains(Keywords::DEFENDER));
    g.move_object(guardian, Exile);
    g.move_object(guardian, Battlefield);
    assert!(g.keywords(guardian).contains(Keywords::DEFENDER));
    assert!(!g.keywords(guardian).contains(Keywords::TRAMPLE));
}

#[test]
fn gauntlet_adds_two_per_red_hit_including_a_departed_planeswalker() {
    let mut g = scenario(P);
    put(&mut g, P, "Pyromancer's Gauntlet", Battlefield);
    let turtle = put(&mut g, Q, "Aegis Turtle", Battlefield);
    let spell = put(&mut g, P, "Shock", Hand);
    cast(&mut g, spell, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 16);
    let walker = put(&mut g, P, "Chandra, Pyromaster", Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    branch(&mut g, activation(walker, 0));
    choose_targets(&mut g, &[Target::Player(Q), Target::Card(turtle)]);
    crate::pay_if_pending(&mut g);
    g.move_object(walker, Exile);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.object_view(turtle).damage, 3);
    let rod = put(&mut g, P, "Rod of Ruin", Battlefield);
    branch(&mut g, activation(rod, 0));
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn rod_targets_either_player_a_creature_a_walker_or_a_battle() {
    let mut base = scenario(P);
    let rod = put(&mut base, P, "Rod of Ruin", Battlefield);
    let creature = put(&mut base, Q, "Hill Giant", Battlefield);
    let walker = put(&mut base, Q, "Chandra, Pyromaster", Battlefield);
    base.add_counter(walker, CounterKind::Loyalty, 4);
    let siege = put(&mut base, P, "Invasion of Ravnica", Battlefield);
    base.add_counter(siege, CounterKind::Defense, 4);
    base.set_battle_protector(base.object_ref(siege), Q);
    base.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut base, activation(rod, 0));
    base.state.players[0].mana[5] = 3;
    branch(&mut base, activation(rod, 0));
    reject(&mut base, target_card(rod));
    for target in [
        Target::Player(P),
        Target::Player(Q),
        Target::Card(creature),
        Target::Card(walker),
        Target::Card(siege),
    ] {
        let mut g = base.clone();
        aim(&mut g, target);
        pay(&mut g);
        assert!(g.object_view(rod).tapped);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if target == Target::Card(creature) {
            let mut blink = g.clone();
            blink.move_object(creature, Exile);
            blink.move_object(creature, Battlefield);
            settle(&mut blink);
            assert_eq!(blink.object_view(creature).damage, 0);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(creature).damage,
            if target == Target::Card(creature) {
                1
            } else {
                0
            }
        );
        for (id, kind) in [
            (walker, CounterKind::Loyalty),
            (siege, CounterKind::Defense),
        ] {
            assert_eq!(
                g.counter_count(id, kind),
                if target == Target::Card(id) { 3 } else { 4 }
            );
        }
        for p in [P, Q] {
            assert_eq!(
                g.state.players[p.index()].life,
                if target == Target::Player(p) { 19 } else { 20 }
            );
        }
    }
}
