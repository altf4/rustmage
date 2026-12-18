//! Live devotion, last-known power and combat decisions involving multiple permanents.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn anax_uses_each_nontoken_casualtys_power_before_the_sweep_including_its_own_devotion() {
    let p = Player::P1;
    for (extra, boost, expected) in [
        (false, false, 2),
        (true, false, 3),
        (false, true, 3),
        (true, true, 4),
    ] {
        let mut g = scenario(p);
        let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        if extra {
            put(&mut g, p, "Underworld Breach", Zone::Battlefield);
        }
        if boost {
            g.add_counter(ally, CounterKind::PlusOne, 1);
        }
        let prior = 1 + i128::from(extra);
        let source = put(&mut g, p, "Anax, Hardened in the Forge", Zone::Hand);
        assert_eq!(stats(&g, source), (prior, 3));
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(stats(&g, source), (prior + 2, 3));
        let spell = put(&mut g, p, "Satyr's Cunning", Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
        cast(&mut g, sweep, None);
        passes(&mut g);
        order(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(stats(&g, source), (prior - 1, 3));
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p).count(), expected);
        for id in g.controlled_token_ids(p) {
            let v = g.object_view(id);
            assert!(v.has_subtype("Satyr") && !v.tapped);
            assert_eq!((v.colors, v.power, v.toughness), (8, 1, 1));
            assert!(g.keywords(id).contains(Keywords::CANT_BLOCK));
        }
    }
}

#[test]
fn anax_still_observes_its_own_death_as_a_token_copy() {
    let p = Player::P1;
    let mut g = scenario(p);
    let anax = put(&mut g, p, "Anax, Hardened in the Forge", Zone::Battlefield);
    put(&mut g, p, "Nightmare Shepherd", Zone::Battlefield);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(anax)));
    passes(&mut g);
    order(&mut g);
    for _ in 0..2 {
        passes(&mut g);
        if g.legal_actions().contains(&Action::PayResolutionLife) {
            branch(&mut g, Action::PayResolutionLife);
        }
    }
    let nightmare = g
        .controlled_token_ids(p)
        .find(|id| g.has_subtype(*id, "Nightmare"))
        .unwrap();
    assert_eq!(stats(&g, nightmare), (1, 1));
    assert_eq!(g.controlled_token_ids(p).count(), 2);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(nightmare)));
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 2);
    assert!(
        g.controlled_token_ids(p)
            .all(|id| g.has_subtype(id, "Satyr"))
    );
}

#[test]
fn cyclops_has_reach_but_two_opposing_attackers_prevent_its_block_even_if_one_leaves() {
    let p = Player::P0;
    let mut g = scenario(p);
    let blocker = put(&mut g, p.other(), "Flummoxed Cyclops", Zone::Battlefield);
    let second = put(&mut g, p, "Flummoxed Cyclops", Zone::Battlefield);
    let attacker = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let alternate = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    assert!(g.keywords(blocker).contains(Keywords::REACH));
    g.begin_step(Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    let mut single = g.clone();
    act(&mut single, Action::FinishAttackers);
    assert!(single.state.stack.is_empty());
    passes(&mut single);
    branch(&mut single, Action::Block { attacker, blocker });
    act(&mut g, Action::Attack { card: second });
    branch(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().id, blocker);
    g.move_object(second, Zone::Hand);
    settle(&mut g);
    assert_eq!(
        g.observe(p).cannot_block_this_combat,
        [g.object_ref(blocker)]
    );
    passes(&mut g);
    reject(&mut g, Action::Block { attacker, blocker });
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: alternate,
        },
    );
}

#[test]
fn incendiary_oracle_replaces_later_deaths_only_for_its_own_actual_damage_this_turn() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Incendiary Oracle", Zone::Battlefield);
    let target = put(&mut g, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    branch(&mut g, activate(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 2));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    g.state.players[p.index()].mana = [8; 6];
    let bite = put(&mut g, p, "Bite Down", Zone::Hand);
    let mut lethal = g.clone();
    announce(
        &mut lethal,
        bite,
        &[Target::Card(source), Target::Card(other)],
    );
    settle(&mut lethal);
    assert_eq!(lethal.object_view(other).zone, Zone::Exile);
    announce(&mut g, bite, &[Target::Card(source), Target::Card(target)]);
    settle(&mut g);
    assert_eq!(g.object_view(target).damage, 3);
    let mut later = g.clone();
    later.state.step = Step::End;
    passes(&mut later);
    assert_eq!(stats(&later, source), (2, 2));
    later.move_object(target, Zone::Graveyard);
    assert_eq!(later.object_view(target).zone, Zone::Graveyard);
    let mut gone = g.clone();
    gone.move_object(source, Zone::Exile);
    gone.move_object(target, Zone::Graveyard);
    assert_eq!(gone.object_view(target).zone, Zone::Graveyard);
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, sweep, None);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Exile);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn purphoros_grants_only_others_haste_and_deploys_a_private_choice_until_the_next_end() {
    let p = Player::P0;
    let mut g = scenario(p);
    let god = put(&mut g, p, "Purphoros, Bronze-Blooded", Zone::Hand);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, god, None);
    settle(&mut g);
    assert_eq!(g.object_view(god).kinds, 32);
    assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    assert!(g.keywords(first).contains(Keywords::HASTE));
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    let invalid =
        ["Shock", "Swiftfoot Boots", "Grizzly Bears"].map(|name| put(&mut g, p, name, Zone::Hand));
    let red = put(&mut g, p, "Nyxborn Brute", Zone::Hand);
    let artifact = put(&mut g, p, "Haywire Mite", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    branch(&mut g, activate(god, 0));
    pay(&mut g);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let view = g.observe(p.other());
    assert!(g.effect_choice_view(p.other()).is_none());
    assert!(!view.objects.iter().any(|o| o.id == red || o.id == artifact));
    for id in invalid {
        let object = g.object_ref(id);
        reject(&mut g, Action::PutHandPermanent { object });
    }
    let mut declined = g.clone();
    branch(&mut declined, Action::DeclineHandEntry);
    assert!(declined.observe(p).delayed_sacrifices.is_empty());
    for id in [red, artifact] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::PutHandPermanent {
                object: g.object_ref(id),
            },
        );
        settle(&mut child);
        assert!(child.on_battlefield(id));
        assert!(child.keywords(id).contains(Keywords::HASTE));
        assert_eq!(child.is_creature(god), id == red);
        if id == red {
            assert_eq!(stats(&child, god), (7, 6));
            assert!(!child.keywords(god).contains(Keywords::HASTE));
            let mut combat = child.clone();
            combat.begin_step(Step::BeginCombat);
            passes(&mut combat);
            reject(&mut combat, Action::Attack { card: god });
            branch(&mut combat, Action::Attack { card: red });
        }
        let mut independent = child.clone();
        independent.move_object(god, Zone::Exile);
        assert!(!independent.keywords(id).contains(Keywords::HASTE));
        for game in [&mut child, &mut independent] {
            game.state.step = Step::Main2;
            passes(game);
            assert!(game.on_battlefield(id));
            assert_eq!(game.state.stack.len(), 1);
            settle(game);
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
            assert!(game.observe(p).delayed_sacrifices.is_empty());
        }
        assert_eq!(child.object_view(god).kinds, 32);
    }
}

#[test]
fn maze_warden_can_fight_another_creature_before_the_labyrinth_removes_it_from_combat() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let source = put(&mut g, p, "Skophos Maze-Warden", Zone::Battlefield);
    let land = put(&mut g, p, "Labyrinth of Skophos", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Labyrinth of Skophos", Zone::Battlefield);
    let attacker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: source,
        },
    );
    act(&mut g, Action::FinishBlockers);
    g.state.players[p.other().index()].mana = [0, 0, 0, 0, 0, 4];
    let mut opposing = g.clone();
    branch(&mut opposing, activate(foreign, 1));
    aim(&mut opposing, Target::Card(attacker));
    pay(&mut opposing);
    assert_eq!(opposing.state.stack.len(), 1);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 5];
    act(&mut g, Action::Pass);
    branch(&mut g, activate(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, source), (4, 3));
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 4]);
    act(&mut g, Action::Pass);
    branch(&mut g, activate(land, 1));
    let mut same = g.clone();
    aim(&mut same, Target::Card(source));
    pay(&mut same);
    assert_eq!(same.state.stack.len(), 1);
    aim(&mut g, Target::Card(attacker));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    passes(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(decline.state.attackers.is_empty());
    assert!(decline.on_battlefield(attacker));
    assert_eq!(decline.object_view(source).damage, 0);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(source).damage, 2);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}

#[test]
fn rider_rechecks_four_power_at_the_start_of_either_combat() {
    let p = Player::P0;
    for active in [p, p.other()] {
        let mut g = scenario(active);
        let rider = put(&mut g, p, "Stampede Rider", Zone::Battlefield);
        let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        put(&mut g, p.other(), "Nyxborn Brute", Zone::Battlefield);
        assert!(g.keywords(rider).contains(Keywords::TRAMPLE));
        let mut small = g.clone();
        small.begin_step(Step::BeginCombat);
        small.prepare_triggers();
        assert!(small.state.stack.is_empty());
        g.add_counter(ally, CounterKind::PlusOne, 1);
        g.begin_step(Step::BeginCombat);
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), 1);
        let mut lost = g.clone();
        lost.move_object(ally, Zone::Hand);
        settle(&mut lost);
        assert_eq!(stats(&lost, rider), (2, 3));
        settle(&mut g);
        assert_eq!(stats(&g, rider), (3, 4));
        g.state.step = Step::End;
        passes(&mut g);
        assert_eq!(stats(&g, rider), (2, 3));
    }
}
