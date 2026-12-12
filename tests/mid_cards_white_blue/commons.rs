use super::*;

#[test]
fn clarion_falcon_and_roost_create_their_distinct_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    for (name, factory, size) in [
        ("Clarion Cathars", Card(5254), (1, 1)),
        ("Falcon Abomination", Card(8111), (2, 2)),
        ("Ominous Roost", Card(8110), (1, 1)),
    ] {
        let c = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, c, None);
        settle(&mut g);
        let list = tokens(&g, p, factory);
        assert_eq!(list.len(), 1);
        assert_eq!(stats(&g, list[0]), size);
        if name == "Falcon Abomination" {
            assert!(g.keywords(c).contains(Keywords::FLYING));
            assert!(g.keywords(list[0]).contains(Keywords::DECAYED));
        }
    }
    let beggar = put(&mut g, p, "Beloved Beggar", Zone::Graveyard);
    disturb(&mut g, beggar);
    settle(&mut g);
    assert_eq!(tokens(&g, p, Card(8110)).len(), 2);
}
#[test]
fn gavony_and_soul_guide_choose_up_to_the_printed_number_of_targets() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let smith = put(&mut g, p, "Gavony Silversmith", Zone::Hand);
    cast(&mut g, smith, None);
    resolve_top(&mut g);
    target_card(&mut g, bear);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    target_card(&mut g, enemy);
    g.move_object(enemy, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
    let gryff = put(&mut g, p, "Soul-Guide Gryff", Zone::Hand);
    cast(&mut g, gryff, None);
    resolve_top(&mut g);
    target_card(&mut g, enemy);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    assert!(g.keywords(gryff).contains(Keywords::FLYING));
    g.move_object(bear, Zone::Graveyard);
    let small = put(&mut g, p, "Goldhound", Zone::Graveyard);
    let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let savior = put(&mut g, p, "Sigardian Savior", Zone::Hand);
    cast(&mut g, savior, None);
    resolve_top(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    target_card(&mut g, bear);
    target_card(&mut g, small);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(g.object_view(small).zone, Zone::Battlefield);
    assert!(g.keywords(savior).contains(Keywords::FLYING));
    g.move_object(savior, Zone::Graveyard);
    g.move_object(savior, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
}
#[test]
fn odrics_outrider_and_the_mob_observe_the_right_deaths() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mob = put(&mut g, p, "Unruly Mob", Zone::Battlefield);
    let rider = put(&mut g, p, "Odric's Outrider", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.move_object(bear, Zone::Graveyard);
    g.prepare_triggers();
    trigger_target(&mut g, Target::Card(rider));
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(stats(&g, rider), (3, 5));
    assert_eq!(stats(&g, mob), (2, 2));
    g.move_object(rider, Zone::Graveyard);
    g.prepare_triggers();
    trigger_target(&mut g, Target::Card(mob));
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(stats(&g, mob), (4, 4));
}
#[test]
fn gavony_trapper_and_stormrider_operate_during_opposing_turns() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    let trap = put(&mut g, p, "Gavony Trapper", Zone::Battlefield);
    let spirit = put(&mut g, p, "Stormrider Spirit", Zone::Hand);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, Action::Pass);
    cast(&mut g, spirit, None);
    settle(&mut g);
    assert!(g.keywords(spirit).contains(Keywords::FLYING));
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, activate(trap, 0));
    target_card(&mut g, foe);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(trap).tapped && g.object_view(foe).tapped);
}
#[test]
fn drownyard_targets_a_player_and_nebelgast_weakens_an_opposing_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Drownyard Amalgam", Zone::Hand);
    cast(&mut g, giant, None);
    resolve_top(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[1].library.len(), 5);
    act(&mut g, activate(giant, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(giant).contains(Keywords::CANT_BE_BLOCKED));
    let spirit = put(&mut g, p.other(), "Nebelgast Intruder", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spirit, None);
    resolve_top(&mut g);
    target_card(&mut g, giant);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (1, 6));
    assert!(g.keywords(spirit).contains(Keywords::FLYING));
    g.finish_cleanup();
    assert_eq!(stats(&g, giant), (3, 6));
    assert!(!g.keywords(giant).contains(Keywords::CANT_BE_BLOCKED));
}
#[test]
fn startle_revenge_and_flip_the_switch_each_make_a_decayed_zombie() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let startle = put(&mut g, p, "Startle", Zone::Hand);
    cast(&mut g, startle, Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(stats(&g, enemy), (1, 3));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(tokens(&g, p, Card(8111)).len(), 1);
    let revenge = put(&mut g, p, "Revenge of the Drowned", Zone::Hand);
    cast(&mut g, revenge, Some(Target::Card(enemy)));
    resolve_top(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    choose(&mut g, |a| {
        matches!(
            a,
            Action::ChooseLibraryDestination {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    settle(&mut g);
    assert_eq!(g.state.players[1].library.last(), Some(&enemy));
    assert_eq!(tokens(&g, p, Card(8111)).len(), 2);
    let flip = put(&mut g, p, "Flip the Switch", Zone::Hand);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, Some(Target::Player(p)));
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, flip, Some(Target::Spell(spell)));
    resolve_top(&mut g);
    let mut paid = g.clone();
    choose(
        &mut paid,
        |a| matches!(a,Action::PayResolutionMana{payment} if payment.iter().sum::<u32>()==4),
    );
    settle(&mut paid);
    assert_eq!(paid.state.players[0].life, 18);
    assert_eq!(tokens(&paid, p, Card(8111)).len(), 3);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(tokens(&g, p, Card(8111)).len(), 3);
}
#[test]
fn investigations_belong_to_the_permanent_controller_and_repeat_on_flashback() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Fateful Absence", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, p.other(), Card(5296)).len(), 1);
    let secrets = put(&mut g, p, "Secrets of the Key", Zone::Hand);
    cast(&mut g, secrets, None);
    settle(&mut g);
    assert_eq!(tokens(&g, p, Card(5296)).len(), 1);
    act(&mut g, Action::AnnounceFlashback { card: secrets });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(tokens(&g, p, Card(5296)).len(), 3);
    assert_eq!(g.object_view(secrets).zone, Zone::Exile);
}
#[test]
fn courage_barrage_and_geistwave_use_live_target_qualities() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let courage = put(&mut g, p, "Homestead Courage", Zone::Hand);
    cast(&mut g, courage, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
    assert!(g.keywords(bear).contains(Keywords::VIGILANCE));
    g.finish_cleanup();
    assert!(!g.keywords(bear).contains(Keywords::VIGILANCE));
    g.state.active = p;
    g.state.priority = p;
    g.state.step = Step::Main1;
    g.state.pending = Pending::Priority;
    g.state.players[0].mana = [8; 6];
    act(&mut g, Action::AnnounceFlashback { card: courage });
    target_card(&mut g, bear);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
    assert_eq!(g.object_view(courage).zone, Zone::Exile);
    let small = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let barrage = put(&mut g, p, "Sungold Barrage", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: barrage });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    target_card(&mut g, bear);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    for controller in [p, p.other()] {
        let artifact = put(&mut g, controller, "Candy Trail", Zone::Battlefield);
        let wave = put(&mut g, p, "Geistwave", Zone::Hand);
        let drawn = g.state.players[0].cards_drawn_this_turn;
        cast(&mut g, wave, Some(Target::Card(artifact)));
        settle(&mut g);
        assert_eq!(g.object_view(artifact).zone, Zone::Hand);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            drawn + u64::from(controller == p)
        );
    }
}
