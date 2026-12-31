//! Black and red targeted spells, ordered choices and zone changes.
use crate::{
    iko::{aim, branch},
    ogw_br_cards::*,
    support::*,
};
use rustmage_core::{cards::*, engine::*};

#[test]
fn sinkhole_exiles_only_a_land_creature_or_hits_a_player_or_planeswalker() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Mountain", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, P, "Narset, Parter of Veils", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let card = ogw(&mut g, P, "Consuming Sinkhole", Zone::Hand);
    let mut damage = g.clone();
    act(&mut damage, Action::AnnounceCast { card });
    reject(&mut damage, Action::ChooseMode { mode: 0 });
    act(&mut damage, Action::ChooseMode { mode: 1 });
    for id in [land, bear] {
        reject(&mut damage, aim_at(Target::Card(id)));
    }
    for target in [Target::Player(P), Target::Player(Q), Target::Card(walker)] {
        let mut trial = damage.clone();
        aim(&mut trial, target);
        pay(&mut trial);
        settle(&mut trial);
        assert_eq!(
            trial.counter_count(walker, CounterKind::Loyalty),
            if target == Target::Card(walker) { 1 } else { 5 }
        );
        for p in [P, Q] {
            assert_eq!(
                trial.state.players[p.index()].life,
                if target == Target::Player(p) { 16 } else { 20 }
            );
        }
    }
    let other = put(&mut g, P, "Island", Zone::Battlefield);
    play(&mut g, "Elemental Uprising", Some(Target::Card(land)));
    settle(&mut g);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, Action::ChooseMode { mode: 0 });
    for id in [other, bear] {
        reject(&mut g, aim_at(Target::Card(id)));
    }
    aim(&mut g, Target::Card(land));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
}

#[test]
fn devour_returns_a_tapped_borrowed_land_as_cost_and_can_be_countered_afterward() {
    let mut g = scenario(P);
    let card = ogw(&mut g, P, "Devour in Flames", Zone::Hand);
    let foe = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let land = put(&mut g, Q, "Swamp", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Island", Zone::Battlefield);
    let walker = put(&mut g, Q, "Narset, Parter of Veils", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    reject(&mut g, Action::AnnounceCast { card });
    g.change_controller(g.object_ref(land), P);
    g.state.objects[land as usize].tapped = true;
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, aim_at(Target::Player(Q)));
    for id in [foe, walker] {
        let mut trial = g.clone();
        aim(&mut trial, Target::Card(id));
        let invalid = cost(&trial, foreign);
        reject(&mut trial, invalid);
        let payment = cost(&trial, land);
        branch(&mut trial, payment);
        finish_payment(&mut trial);
        assert_eq!(trial.object_view(land).zone, Zone::Hand);
        assert_eq!(trial.object_view(land).owner, Q);
        assert_eq!(trial.object_view(card).zone, Zone::Stack);
        let mut countered = trial.clone();
        act(&mut countered, Action::Pass);
        let deny = put(&mut countered, Q, "Negate", Zone::Hand);
        cast(&mut countered, deny, Some(Target::Spell(card)));
        settle(&mut countered);
        assert_eq!(countered.object_view(land).zone, Zone::Hand);
        assert_eq!(countered.object_view(foe).damage, 0);
        assert_eq!(countered.counter_count(walker, CounterKind::Loyalty), 6);
        settle(&mut trial);
        assert_eq!(trial.object_view(foe).damage, if id == foe { 5 } else { 0 });
        assert_eq!(
            trial.counter_count(walker, CounterKind::Loyalty),
            if id == walker { 1 } else { 6 }
        );
    }
}

#[test]
fn flaying_tendrils_shrinks_only_current_creatures_but_replaces_later_deaths_too() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Flaying Tendrils", None);
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Exile);
    assert_eq!(stats(&g, enemy), (1, 1));
    let late = enter(&mut g, "Grizzly Bears");
    assert_eq!(stats(&g, late), (2, 2));
    play(&mut g, "Shock", Some(Target::Card(late)));
    settle(&mut g);
    assert_eq!(g.object_view(late).zone, Zone::Exile);
    g.finish_cleanup();
    assert_eq!(stats(&g, enemy), (3, 3));
    assert_eq!(
        g.move_object(enemy, Zone::Graveyard).destination,
        Zone::Graveyard
    );
}

#[test]
fn kozileks_return_exiles_itself_only_for_a_large_eldrazi_cast_and_sweeps_before_entry() {
    let mut g = scenario(P);
    let small = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let spell = play(&mut g, "Kozilek's Return", None);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    assert_eq!(g.object_view(turtle).damage, 2);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    let drone = enter(&mut g, "Slaughter Drone");
    let large = enter(&mut g, "Ancient Brontodon");
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    let source = play(&mut g, "Dread Defiler", None);
    assert_eq!(g.state.stack.len(), 2);
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Graveyard);
    settle(&mut stale);
    assert!(stale.on_battlefield(drone));
    passes(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(spell).zone, Zone::Graveyard);
    assert!(declined.on_battlefield(drone));
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.object_view(source).zone, Zone::Stack);
    assert_eq!(g.object_view(large).damage, 5);
    assert_eq!(g.object_view(turtle).zone, Zone::Graveyard);
    assert_eq!(g.object_view(drone).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(source));
    assert_eq!(g.object_view(source).damage, 0);
}

#[test]
fn strike_exiles_indestructible_creatures_but_leaves_a_new_incarnation_alone() {
    let mut g = scenario(P);
    let id = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.objects[id as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    let card = ogw(&mut g, P, "Oblivion Strike", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, aim_at(Target::Player(Q)));
    aim(&mut g, Target::Card(id));
    pay(&mut g);
    let mut blink = g.clone();
    blink.move_object(id, Zone::Exile);
    blink.move_object(id, Zone::Battlefield);
    settle(&mut blink);
    assert!(blink.on_battlefield(id));
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
}

#[test]
fn press_into_service_allows_overlap_but_never_steals_a_different_supported_creature() {
    for support in [false, true] {
        let mut g = scenario(P);
        let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Grizzly Bears", Zone::Battlefield));
        for id in [first, second] {
            g.state.objects[id as usize].tapped = true;
        }
        let card = ogw(&mut g, P, "Press into Service", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        if support {
            act(&mut g, aim_at(Target::Card(first)));
            reject(&mut g, aim_at(Target::Card(first)));
            act(&mut g, aim_at(Target::Card(second)));
        } else {
            act(&mut g, Action::FinishTargets);
        }
        aim(&mut g, Target::Card(second));
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(second, Zone::Exile);
        settle(&mut stale);
        settle(&mut g);
        for world in [&g, &stale] {
            assert_eq!(
                world.counter_count(first, CounterKind::PlusOne),
                u64::from(support)
            );
            assert_eq!(world.object_view(first).controller, Q);
            assert!(world.object_view(first).tapped);
            assert!(!world.keywords(first).contains(Keywords::HASTE));
        }
        assert_eq!(
            g.counter_count(second, CounterKind::PlusOne),
            u64::from(support)
        );
        assert_eq!(g.object_view(second).controller, P);
        assert!(!g.object_view(second).tapped);
        assert!(g.keywords(second).contains(Keywords::HASTE));
        g.finish_cleanup();
        assert_eq!(g.object_view(second).controller, Q);
        assert!(!g.keywords(second).contains(Keywords::HASTE));
        assert_eq!(
            g.counter_count(second, CounterKind::PlusOne),
            u64::from(support)
        );
    }
}

#[test]
fn reality_hemorrhage_requires_red_mana_but_pierces_protection_from_red() {
    let mut g = scenario(P);
    let protected = put(&mut g, Q, "Vedalken Outlander", Zone::Battlefield);
    let card = ogw(&mut g, P, "Reality Hemorrhage", Zone::Hand);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    let mut red = g.clone();
    act(&mut red, Action::AnnounceCast { card: shock });
    reject(&mut red, aim_at(Target::Card(protected)));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, Action::AnnounceCast { card });
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    act(&mut g, Action::AnnounceCast { card });
    for target in [Target::Player(Q), Target::Card(protected)] {
        let mut trial = g.clone();
        aim(&mut trial, target);
        pay(&mut trial);
        assert_eq!(trial.object_view(card).colors, 0);
        assert_eq!(trial.state.players[0].mana, [0; 6]);
        settle(&mut trial);
        assert_eq!(trial.on_battlefield(protected), target == Target::Player(Q));
        assert_eq!(
            trial.state.players[1].life,
            if target == Target::Player(Q) { 18 } else { 20 }
        );
    }
}

#[test]
fn punishment_recomputes_both_private_costs_between_the_two_losses() {
    let mut g = scenario(P);
    let [a, b, c] = ["Island", "Shock", "Mountain"].map(|name| put(&mut g, Q, name, Zone::Hand));
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, Q, "Narset, Parter of Veils", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    let card = ogw(&mut g, P, "Remorseless Punishment", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, aim_at(Target::Player(P)));
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let mut losses = g.clone();
    for _ in 0..2 {
        act(&mut losses, Action::DeclineResolutionMana);
    }
    settle(&mut losses);
    assert_eq!(losses.state.players[1].life, 10);
    assert_eq!(losses.state.players[1].damage_received_this_turn, 0);
    assert_eq!(losses.hand_count(Q), 3);

    let discard = Action::ChooseResolutionCost { index: 0 };
    let sacrifice = Action::ChooseResolutionCost { index: 1 };
    let commit = Action::PayResolutionMana { payment: [0; 6] };
    act(&mut g, discard.clone());
    let first = cost(&g, a);
    act(&mut g, first.clone());
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert!(
        g.observe(P)
            .resolution_payment
            .unwrap()
            .selected_objects
            .is_empty()
    );
    assert_eq!(
        g.observe(Q).resolution_payment.unwrap().selected_objects,
        [g.object_ref(a)]
    );
    reject(&mut g, commit.clone());
    reject(&mut g, first);
    let second = cost(&g, b);
    branch(&mut g, second);
    act(&mut g, commit.clone());
    for id in [a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(c).zone, Zone::Hand);
    reject(&mut g, discard);
    reject(&mut g, Action::Pass);
    act(&mut g, sacrifice);
    let wrong = cost(&g, land);
    reject(&mut g, wrong);
    for id in [bear, walker] {
        let mut trial = g.clone();
        let choice = cost(&trial, id);
        branch(&mut trial, choice);
        act(&mut trial, commit.clone());
        settle(&mut trial);
        assert_eq!(trial.object_view(id).zone, Zone::Graveyard);
        assert_eq!(trial.state.players[1].life, 20);
    }
}

#[test]
fn tears_ignores_a_counterspell_but_rechecks_flying_before_damage() {
    let mut g = scenario(P);
    let ground = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let flyer = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    g.state.objects[flyer as usize].gained_keywords = Keywords::FLYING;
    let card = ogw(&mut g, P, "Tears of Valakut", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, aim_at(Target::Card(ground)));
    aim(&mut g, Target::Card(flyer));
    pay(&mut g);
    let mut lost = g.clone();
    lost.state.objects[flyer as usize].gained_keywords = Keywords::NONE;
    settle(&mut lost);
    assert_eq!(lost.object_view(flyer).damage, 0);
    act(&mut g, Action::Pass);
    let deny = put(&mut g, Q, "Negate", Zone::Hand);
    cast(&mut g, deny, Some(Target::Spell(card)));
    passes(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.object_view(flyer).damage, 5);
}

#[test]
fn endurance_boosts_until_cleanup_and_regenerates_only_the_first_destruction() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    play(&mut g, "Unnatural Endurance", Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 2));
    assert!(!g.object_view(bear).tapped);
    assert_eq!(
        g.observe(P).regeneration_shields[0].recipient,
        g.object_ref(bear)
    );
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert_eq!(stats(&expired, bear), (2, 2));
    assert!(expired.observe(P).regeneration_shields.is_empty());
    let mut shrunk = g.clone();
    play(&mut shrunk, "Grasp of Darkness", Some(Target::Card(bear)));
    settle(&mut shrunk);
    assert_eq!(shrunk.object_view(bear).zone, Zone::Graveyard);
    play(&mut g, "Shock", Some(Target::Card(bear)));
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.object_view(bear).damage, 0);
    assert!(g.observe(P).regeneration_shields.is_empty());
    play(&mut g, "Murder", Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn witness_exiles_up_to_the_available_hand_without_discarding_and_always_drains_two() {
    for count in [0, 1, 3] {
        let mut g = scenario(P);
        let hand: Vec<_> = ["Fiery Temper", "Bear Cub", "Island"]
            .iter()
            .take(count)
            .map(|name| put(&mut g, Q, name, Zone::Hand))
            .collect();
        let card = ogw(&mut g, P, "Witness the End", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, aim_at(Target::Player(P)));
        aim(&mut g, Target::Player(Q));
        pay(&mut g);
        passes(&mut g);
        for &id in hand.iter().take(2) {
            assert_eq!(g.actor(), Some(Q));
            assert_eq!(g.state.players[1].life, 20);
            assert!(g.observe(P).objects.iter().all(|o| !hand.contains(&o.id)));
            let object = g.object_ref(id);
            branch(&mut g, Action::SelectResolutionExile { object });
        }
        settle(&mut g);
        for (i, &id) in hand.iter().enumerate() {
            if i < 2 {
                assert_eq!(g.object_view(id).zone, Zone::Exile);
                assert!(g.observe(P).objects.iter().any(|o| o.id == id));
            } else {
                assert_eq!(g.object_view(id).zone, Zone::Hand);
            }
        }
        assert_eq!(g.state.players[1].cards_discarded_this_turn, 0);
        assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 18));
    }
}
