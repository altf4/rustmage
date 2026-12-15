use super::*;
use iko::aim;

#[test]
fn dart_draws_and_locks_only_the_targets_next_controller_untap() {
    let mut g = scenario(P);
    let dart = put(&mut g, P, "Sleeper Dart", Zone::Hand);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    cast(&mut g, dart, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[0].mana, [0; 6]);

    branch(&mut g, activate(dart, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    assert_eq!(g.object_view(dart).zone, Zone::Graveyard);
    let mut blink = g.clone();
    blink.move_object(bear, Zone::Exile);
    blink.move_object(bear, Zone::Battlefield);
    settle(&mut blink);
    blink.state.objects[bear as usize].tapped = true;
    blink.state.active = Q;
    assert!(!blink.untap_active_player());
    assert!(!blink.object_view(bear).tapped);

    settle(&mut g);
    assert!(!g.object_view(bear).tapped);
    g.state.objects[bear as usize].tapped = true;
    g.state.objects[land as usize].tapped = true;
    assert!(!g.untap_active_player());
    g.state.active = Q;
    assert!(!g.untap_active_player());
    assert!(g.object_view(bear).tapped);
    assert!(!g.object_view(land).tapped);
    assert!(!g.untap_active_player());
    assert!(!g.object_view(bear).tapped);
}

#[test]
fn trap_can_flash_in_and_must_tap_and_pay_four_before_sacrificing_for_damage() {
    let mut g = scenario(Q);
    let trap = put(&mut g, P, "Springjaw Trap", Zone::Hand);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, Q, "Swamp", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 5];
    act(&mut g, Action::Pass);
    cast(&mut g, trap, None);
    settle(&mut g);
    if g.actor() == Some(Q) {
        act(&mut g, Action::Pass);
    }
    assert_eq!(g.state.players[0].mana[5], 4);
    g.state.objects[trap as usize].tapped = true;
    reject(&mut g, activate(trap, 0));
    g.state.objects[trap as usize].tapped = false;
    g.state.players[0].mana[5] = 3;
    reject(&mut g, activate(trap, 0));
    g.state.players[0].mana[5] = 4;
    branch(&mut g, activate(trap, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    for target in [Target::Player(Q), Target::Card(giant)] {
        let mut child = g.clone();
        aim(&mut child, target);
        pay(&mut child);
        assert_eq!(child.state.players[0].mana, [0; 6]);
        assert_eq!(child.object_view(trap).zone, Zone::Graveyard);
        assert_eq!(child.state.players[1].life, 20);
        settle(&mut child);
        let face = target == Target::Player(Q);
        assert_eq!(child.state.players[1].life, if face { 17 } else { 20 });
        assert_eq!(child.on_battlefield(giant), face);
    }
}

#[test]
fn enclave_uses_power_at_activation_and_keeps_the_draw_after_removal() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Bonders' Enclave", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    assert!(!g.object_view(land).tapped);
    iko_mana::assert_colors(&mut g, land, &[5]);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, activate(land, 1));
    g.add_counter(giant, CounterKind::PlusOne, 1);
    g.state.players[0].mana[5] = 2;
    reject(&mut g, activate(land, 1));
    g.state.players[0].mana[5] = 3;
    branch(&mut g, activate(land, 1));
    pay(&mut g);
    assert!(g.object_view(land).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.move_object(giant, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

fn combat(g: &mut Game, active: Player) {
    g.state.active = active;
    g.state.priority = active;
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
}

#[test]
fn giant_collects_all_ten_kinds_exactly_once_and_replays_the_same_order() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Crystalline Giant", Zone::Hand);
    cast(&mut g, giant, None);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (3, 3));
    assert_eq!(g.object_view(giant).kinds, 17);
    combat(&mut g, Q);
    assert!(g.state.stack.is_empty());
    g.add_counter(giant, CounterKind::Foreshadow, 5);
    for acquired in 1..=11 {
        combat(&mut g, P);
        assert_eq!(g.state.stack.len(), 1);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.object_view(giant).counters.total(), 5 + acquired.min(10));
    }
    assert_eq!(stats(&g, giant), (4, 4));
    for kind in [
        CounterKind::PlusOne,
        CounterKind::FirstStrike,
        CounterKind::Vigilance,
        CounterKind::Deathtouch,
        CounterKind::Hexproof,
        CounterKind::Trample,
        CounterKind::Lifelink,
        CounterKind::Flying,
        CounterKind::Reach,
        CounterKind::Menace,
    ] {
        assert_eq!(g.counter_count(giant, kind), 1, "{kind:?}");
    }
}

#[test]
fn ozolith_copies_different_departures_and_can_move_the_updated_inventory_to_an_opponent() {
    let mut g = scenario(P);
    let rock = put(&mut g, P, "The Ozolith", Zone::Hand);
    cast(&mut g, rock, None);
    settle(&mut g);
    let mine = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    g.add_counter(foe, CounterKind::Trample, 1);
    g.add_counter(land, CounterKind::PlusOne, 1);
    combat(&mut g, P);
    assert!(g.state.stack.is_empty());
    let mut ignored = g.clone();
    ignored.move_object(foe, Zone::Graveyard);
    ignored.move_object(land, Zone::Hand);
    ignored.move_object(mine, Zone::Exile);
    ignored.prepare_triggers();
    assert!(ignored.state.stack.is_empty() && ignored.state.pending_triggers.is_empty());

    g.add_counter(mine, CounterKind::PlusOne, 2);
    g.add_counter(mine, CounterKind::Flying, 1);
    g.state.players[0].mana[1] = 1;
    let bounce = put(&mut g, P, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(mine)));
    settle(&mut g);
    assert_eq!(g.object_view(mine).zone, Zone::Hand);
    assert_eq!(g.counter_count(rock, CounterKind::Flying), 1);
    assert_eq!(g.counter_count(rock, CounterKind::PlusOne), 2);
    g.create_tokens(P, Card::from_catalogue_id(5241), 1, false);
    let soldier = g.controlled_token_ids(P).next().unwrap();
    g.add_counter(soldier, CounterKind::Vigilance, 2);
    g.move_object(soldier, Zone::Exile);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.counter_count(rock, CounterKind::Vigilance), 2);
    combat(&mut g, Q);
    assert!(g.state.stack.is_empty());
    combat(&mut g, P);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    aim(&mut g, Target::Card(foe));
    let mut empty = g.clone();
    empty.remove_all_counters(rock);
    settle(&mut empty);
    assert_eq!(empty.object_view(foe).counters.total(), 1);
    g.add_counter(rock, CounterKind::Menace, 1);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(rock).counters.total(), 6);
    assert_eq!(decline.object_view(foe).counters.total(), 1);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert!(g.object_view(rock).counters.is_empty());
    assert_eq!(g.object_view(foe).counters.total(), 7);
    assert_eq!(g.counter_count(foe, CounterKind::Menace), 1);
    assert_eq!(g.counter_count(foe, CounterKind::Vigilance), 2);
    assert_eq!(g.counter_count(foe, CounterKind::Flying), 1);
    assert_eq!(g.counter_count(foe, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(foe, CounterKind::Trample), 1);
}
