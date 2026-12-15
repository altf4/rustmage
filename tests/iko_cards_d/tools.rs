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
