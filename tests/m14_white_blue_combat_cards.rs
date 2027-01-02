//! Attacker and blocker legality, damage steps and live Sliver grants.
use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn slivers_share_flight_double_strike_and_cumulative_toughness_only_with_their_own_team() {
    let mut g = scenario(P);
    let sky = put(&mut g, P, "Galerider Sliver", Battlefield);
    let blade = put(&mut g, P, "Bonescythe Sliver", Battlefield);
    let steel = [(); 2].map(|_| put(&mut g, P, "Steelform Sliver", Battlefield));
    let other = put(&mut g, Q, "Sliver Construct", Battlefield);
    let warden = put(&mut g, P, "Warden of Evos Isle", Battlefield);
    let spell = put(&mut g, P, "Sliver Construct", Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[0].mana[5] = 3;
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let hive = put(&mut g, P, "Hive Stirrings", Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 2];
    cast(&mut g, hive, None);
    settle(&mut g);
    let both = Keywords::FLYING.union(Keywords::DOUBLE_STRIKE);
    assert!(!g.keywords(other).intersects(both));
    assert!(!g.keywords(warden).contains(Keywords::DOUBLE_STRIKE));
    for id in [other, warden] {
        assert_eq!(stats(&g, id), (2, 2));
    }
    for id in [blade, steel[0], steel[1], spell] {
        assert_eq!(stats(&g, id), (2, 4));
        assert!(g.keywords(id).contains(both));
    }
    assert_eq!(stats(&g, sky), (1, 3));
    assert!(g.keywords(sky).contains(both));
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for &id in &tokens {
        assert_eq!(stats(&g, id), (1, 3));
        assert!(g.keywords(id).contains(both));
    }
    g.move_object(sky, Graveyard);
    assert!(!g.keywords(spell).contains(Keywords::FLYING));
    assert!(g.keywords(spell).contains(Keywords::DOUBLE_STRIKE));
    let burn = put(&mut g, P, "Shock", Hand);
    g.state.players[0].mana[3] = 1;
    cast(&mut g, burn, Some(Target::Card(tokens[0])));
    settle(&mut g);
    assert_eq!(g.object_view(tokens[0]).damage, 2);
    g.move_object(steel[0], Graveyard);
    g.state_based_actions();
    assert!(!g.on_battlefield(tokens[0]));
    assert_eq!(stats(&g, tokens[1]), (1, 2));
}

#[test]
fn a_sliver_that_loses_its_type_still_grants_to_others_until_it_leaves_after_first_strike() {
    let mut g = scenario(P);
    let blade = put(&mut g, P, "Bonescythe Sliver", Battlefield);
    let other = put(&mut g, P, "Sentinel Sliver", Battlefield);
    g.add_counter(blade, CounterKind::PlusOne, 2);
    let change = put(&mut g, P, "Nameless Inversion", Hand);
    cast(&mut g, change, Some(Target::Card(blade)));
    settle(&mut g);
    assert!(!g.has_subtype(blade, "Sliver"));
    assert!(!g.keywords(blade).contains(Keywords::DOUBLE_STRIKE));
    assert!(g.keywords(other).contains(Keywords::DOUBLE_STRIKE));
    attack(&mut g, other);
    advance(&mut g, |g| g.state.step == Step::FirstStrikeDamage);
    assert_eq!(g.state.players[1].life, 18);
    let mut both = g.clone();
    advance(&mut both, |g| g.state.step == Step::Main2);
    assert_eq!(both.state.players[1].life, 16);
    let burn = put(&mut g, P, "Shock", Hand);
    g.state.players[0].mana[3] = 1;
    cast(&mut g, burn, Some(Target::Card(blade)));
    settle(&mut g);
    assert_eq!(g.object_view(blade).zone, Graveyard);
    assert!(!g.keywords(other).contains(Keywords::DOUBLE_STRIKE));
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn stonehorn_pays_for_two_temporary_keywords_and_gains_only_once_per_hit() {
    let mut g = scenario(P);
    let chanter = put(&mut g, P, "Stonehorn Chanter", Battlefield);
    assert_eq!(stats(&g, chanter), (4, 4));
    let grants = Keywords::VIGILANCE.union(Keywords::LIFELINK);
    assert!(!g.keywords(chanter).intersects(grants));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 4];
    reject(&mut g, activation(chanter, 0));
    for late in [false, true] {
        let mut child = g.clone();
        if late {
            attack(&mut child, chanter);
            assert!(child.object_view(chanter).tapped);
        }
        for _ in 0..2 {
            child.state.players[0].mana = [1, 0, 0, 0, 0, 5];
            branch(&mut child, activation(chanter, 0));
            pay(&mut child);
            assert_eq!(child.state.players[0].mana, [0; 6]);
            settle(&mut child);
        }
        if !late {
            attack(&mut child, chanter);
        }
        assert!(child.keywords(chanter).contains(grants));
        assert_eq!(child.object_view(chanter).tapped, late);
        advance(&mut child, |g| g.state.step == Step::Main2);
        assert_eq!(
            (child.state.players[0].life, child.state.players[1].life),
            (24, 16)
        );
        child.finish_cleanup();
        assert!(!child.keywords(chanter).intersects(grants));
    }
}

#[test]
fn wall_of_swords_cannot_attack_but_blocks_a_flier_with_its_printed_body() {
    let mut g = scenario(P);
    let wall = put(&mut g, P, "Wall of Swords", Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 3];
    cast(&mut g, wall, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(
        g.keywords(wall)
            .contains(Keywords::FLYING.union(Keywords::DEFENDER))
    );
    assert_eq!(stats(&g, wall), (3, 5));
    let bird = put(&mut g, Q, "Seacoast Drake", Battlefield);
    g.state.objects[wall as usize].summoning_sick = false;
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: wall });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.pending == Pending::Attackers
    });
    act(&mut g, Action::Attack { card: bird });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    branch(
        &mut g,
        Action::Block {
            attacker: bird,
            blocker: wall,
        },
    );
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.object_view(bird).zone, Graveyard);
    assert_eq!(g.object_view(wall).damage, 1);
}

#[test]
fn seraph_absorbs_lethal_trample_assignment_but_only_prevents_preventable_combat_damage() {
    for preventable in [false, true] {
        let mut g = scenario(P);
        if !preventable {
            put(&mut g, P, "Frenzied Baloth", Battlefield);
        }
        let attacker = put(&mut g, P, "Colossal Dreadmaw", Battlefield);
        let blocker = put(&mut g, Q, "Seraph of the Sword", Battlefield);
        assert!(g.keywords(blocker).contains(Keywords::FLYING));
        assert_eq!(stats(&g, blocker), (3, 3));
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        let target = Target::Card(blocker);
        let range = g.damage_assignment_range().unwrap();
        assert_eq!((range.target, range.minimum), (target, 3));
        reject(&mut g, Action::AssignDamage { target, amount: 2 });
        branch(&mut g, Action::AssignDamage { target, amount: 3 });
        assert_eq!(g.state.players[1].life, 17);
        assert_eq!(g.object_view(attacker).damage, 3);
        assert_eq!(g.on_battlefield(blocker), preventable);
        if preventable {
            assert_eq!(g.object_view(blocker).damage, 0);
            let burn = put(&mut g, P, "Lightning Strike", Hand);
            g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
            cast(&mut g, burn, Some(target));
            settle(&mut g);
            assert_eq!(g.object_view(blocker).zone, Graveyard);
        }
    }
}

#[test]
fn spy_walks_a_nonbasic_island_and_reveals_one_random_hand_card_per_hit() {
    let mut g = scenario(P);
    let spy = put(&mut g, P, "Merfolk Spy", Battlefield);
    let guard = put(&mut g, Q, "Bear Cub", Battlefield);
    let island = put(&mut g, Q, "Hallowed Fountain", Battlefield);
    let cards = ["Swamp", "Shock", "Island"].map(|name| put(&mut g, Q, name, Hand));
    assert_eq!(stats(&g, spy), (1, 1));
    g.add_counter(spy, CounterKind::PlusOne, 2);
    assert!(g.observe(P).known_hand.is_empty());
    attack(&mut g, spy);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    let block = Action::Block {
        attacker: spy,
        blocker: guard,
    };
    reject(&mut g, block.clone());
    let mut blocked = g.clone();
    blocked.move_object(island, Graveyard);
    act(&mut blocked, block);
    act(&mut blocked, Action::FinishBlockers);
    advance(&mut blocked, |g| g.state.step == Step::Main2);
    assert!(blocked.observe(P).known_hand.is_empty());
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.observe(P).known_hand.is_empty());
    act(&mut g, Action::Pass);
    let before = g.snapshot();
    branch(&mut g, Action::Pass);
    let after = g.snapshot();
    let known = g.observe(P).known_hand;
    assert_eq!(known.len(), 1);
    assert!(cards.contains(&known[0].card));
    assert_eq!(known, g.observe(Q).known_hand);
    for id in cards {
        assert_eq!(g.object_view(id).zone, Hand);
        assert_eq!(
            g.observe(P).objects.iter().any(|o| o.id == id),
            id == known[0].card
        );
    }
    g.restore(&before).unwrap();
    act(&mut g, Action::Pass);
    assert_eq!(g.snapshot(), after);
}
