//! Exercise the inherited implementations through the Eldraine card identities.
use crate::common::*;

#[test]
fn charming_prince_scries_gains_or_flickers_another_owned_creature() {
    let mut g = scenario(P0);
    let prince = put(&mut g, P0, "Charming Prince", Zone::Hand);
    let stolen = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let borrowed = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let old = g.object_ref(stolen);
    g.record_control(old, P1, None);
    g.record_control(g.object_ref(borrowed), P0, None);
    cast(&mut g, prince, None);
    pass_pair(&mut g);
    assert_eq!(stats(&g, prince), (2, 2));
    let mut scry = g.clone();
    branch(&mut scry, Action::ChooseMode { mode: 0 });
    pass_pair(&mut scry);
    let cards = scry.observe(P0).library_choice.unwrap().remaining;
    assert_eq!(cards.len(), 2);
    assert!(scry.observe(P1).library_choice.is_none());
    for card in cards {
        branch(
            &mut scry,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    settle(&mut scry);
    assert_eq!(scry.hand_count(P0), 0);
    let mut gain = g.clone();
    branch(&mut gain, Action::ChooseMode { mode: 1 });
    settle(&mut gain);
    assert_eq!(life(&gain), [23, 20]);
    branch(&mut g, Action::ChooseMode { mode: 2 });
    reject(&mut g, target(prince));
    reject(&mut g, target(borrowed));
    aim(&mut g, Target::Card(stolen));
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Exile);
    g.move_object(prince, Zone::Graveyard);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert!(g.on_battlefield(stolen));
    assert_ne!(g.object_ref(stolen), old);
    assert_eq!(g.object_view(stolen).controller, P0);
}

#[test]
fn glass_casket_holds_an_opposing_small_creature_until_its_exact_source_leaves() {
    let mut g = scenario(P0);
    let casket = put(&mut g, P0, "Glass Casket", Zone::Hand);
    let own = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let large = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let knight = put(&mut g, P1, "Knight of the Keep", Zone::Battlefield);
    let old = g.object_ref(knight);
    g.add_counter(knight, CounterKind::PlusOne, 1);
    cast(&mut g, casket, None);
    pass_pair(&mut g);
    reject(&mut g, target(own));
    reject(&mut g, target(large));
    aim(&mut g, Target::Card(knight));
    let mut gone = g.clone();
    gone.move_object(casket, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_ref(knight), old);
    assert!(gone.on_battlefield(knight));
    settle(&mut g);
    assert_eq!(g.object_view(knight).zone, Zone::Exile);
    g.move_object(casket, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert!(g.on_battlefield(knight));
    assert_eq!(g.object_view(knight).controller, P1);
    assert_ne!(g.object_ref(knight), old);
    assert_eq!(stats(&g, knight), (3, 2));
}

#[test]
fn linden_gains_for_each_white_attacker_and_stays_untapped() {
    let mut g = scenario(P0);
    let queen = put(&mut g, P0, "Linden, the Steadfast Queen", Zone::Battlefield);
    let white = put(&mut g, P0, "Knight of the Keep", Zone::Battlefield);
    let bear = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P0, "Youthful Knight", Zone::Battlefield);
    let foe = put(&mut g, P1, "Youthful Knight", Zone::Battlefield);
    assert_eq!(stats(&g, queen), (3, 3));
    assert!(g.keywords(queen).contains(Keywords::VIGILANCE));
    let mut theirs = g.clone();
    theirs.state.active = P1;
    theirs.state.priority = P1;
    attack(&mut theirs, &[foe]);
    assert!(theirs.state.stack.is_empty());
    attack(&mut g, &[queen, white, bear]);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(!g.object_view(queen).tapped && !g.object_view(idle).tapped);
    assert!(g.object_view(white).tapped && g.object_view(bear).tapped);
    pass_pair(&mut g);
    assert_eq!(life(&g), [21, 20]);
    settle(&mut g);
    assert_eq!(life(&g), [22, 20]);
}

#[test]
fn syr_alin_buffs_other_controlled_creatures_during_the_attack_turn() {
    let mut g = scenario(P0);
    let knight = put(&mut g, P0, "Syr Alin, the Lion's Claw", Zone::Battlefield);
    let attacker = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(knight).contains(Keywords::FIRST_STRIKE));
    attack(&mut g, &[knight, attacker]);
    settle(&mut g);
    assert_eq!(stats(&g, knight), (4, 4));
    for id in [attacker, idle] {
        assert_eq!(stats(&g, id), (3, 3));
    }
    let late = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    for id in [foe, late] {
        assert_eq!(stats(&g, id), (2, 2));
    }
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::Block {
            attacker: knight,
            blocker: foe,
        },
    );
    act(&mut g, Action::FinishBlockers);
    pass_pair(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(g.object_view(knight).damage, 0);
    assert_eq!(life(&g), [20, 20]);
    pass_pair(&mut g);
    assert_eq!(life(&g), [20, 17]);
    g.state.step = Step::End;
    pass_pair(&mut g);
    for id in [attacker, idle] {
        assert_eq!(stats(&g, id), (2, 2));
    }
}

#[test]
fn charmed_sleep_taps_then_suppresses_the_ordinary_untap() {
    let mut g = scenario(P0);
    let aura = put(&mut g, P0, "Charmed Sleep", Zone::Hand);
    let bear = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let bow = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    branch(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target(bow));
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    pass_pair(&mut g);
    assert!(!g.object_view(bear).tapped);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bear)));
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    g.state.active = P1;
    g.state.priority = P1;
    g.untap_active_player();
    assert!(g.object_view(bear).tapped);
    let mut effect = g.clone();
    let trick = put(&mut effect, P1, "Shore Up", Zone::Hand);
    cast(&mut effect, trick, Some(Target::Card(bear)));
    settle(&mut effect);
    assert!(!effect.object_view(bear).tapped);
    assert!(effect.on_battlefield(aura));
    g.move_object(aura, Zone::Graveyard);
    g.untap_active_player();
    assert!(!g.object_view(bear).tapped);
}

#[test]
fn faerie_vandal_flashes_in_and_grows_on_the_second_draw_of_either_turn() {
    for active in [P0, P1] {
        let mut g = scenario(active);
        let vandal = put(&mut g, P0, "Faerie Vandal", Zone::Hand);
        let host = put(&mut g, active, "Bear Cub", Zone::Hand);
        g.draw(P0);
        cast(&mut g, host, None);
        if active == P1 {
            act(&mut g, Action::Pass);
        }
        cast_exact(&mut g, vandal, None, [0, 1, 0, 0, 0, 1]);
        settle(&mut g);
        assert!(
            g.keywords(vandal)
                .contains(Keywords::FLASH.union(Keywords::FLYING))
        );
        for _ in 0..2 {
            g.draw(P1);
            g.prepare_triggers();
            assert!(g.state.stack.is_empty());
        }
        assert_eq!(stats(&g, vandal), (1, 2));
        g.draw(P0);
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        g.draw(P0);
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
        assert_eq!(g.counter_count(vandal, CounterKind::PlusOne), 1);
        assert_eq!(stats(&g, vandal), (2, 3));
    }
}

#[test]
fn opt_scries_before_drawing_the_new_top_card() {
    let mut g = scenario(P0);
    let opt = put(&mut g, P0, "Opt", Zone::Hand);
    let second = put(&mut g, P0, "Island", Zone::Library);
    let top = put(&mut g, P0, "Bear Cub", Zone::Library);
    cast_exact(&mut g, opt, None, [0, 1, 0, 0, 0, 0]);
    pass_pair(&mut g);
    assert_eq!(g.hand_count(P0), 0);
    let seen = g.observe(P0).library_choice.unwrap().remaining;
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].id, top);
    assert!(g.observe(P1).library_choice.is_none());
    for (destination, drawn, other) in [
        (LibraryDestination::Top, top, second),
        (LibraryDestination::Bottom, second, top),
    ] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ArrangeLibrary {
                card: top,
                destination,
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(drawn).zone, Zone::Hand);
        assert_eq!(child.object_view(other).zone, Zone::Library);
        assert_eq!(child.hand_count(P0), 1);
        assert!(
            child
                .observe(P1)
                .objects
                .iter()
                .all(|o| o.id != drawn && o.id != other)
        );
    }
}

#[test]
fn run_away_together_requires_different_controllers_and_returns_to_owners() {
    let mut g = scenario(P0);
    let spell = put(&mut g, P0, "Run Away Together", Zone::Hand);
    let owned = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let same = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let stolen = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.record_control(g.object_ref(stolen), P1, None);
    branch(&mut g, Action::AnnounceCast { card: spell });
    branch(&mut g, target(owned));
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(same));
    aim(&mut g, Target::Card(stolen));
    pay(&mut g);
    let mut partial = g.clone();
    partial.move_object(owned, Zone::Exile);
    settle(&mut partial);
    assert_eq!(partial.object_view(owned).zone, Zone::Exile);
    assert_eq!(partial.object_view(stolen).zone, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.hand_count(P0), 2);
    assert_eq!(g.hand_count(P1), 0);
    for id in [owned, stolen] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert_eq!(g.object_view(id).owner, P0);
    }
    assert!(g.on_battlefield(same));
}
