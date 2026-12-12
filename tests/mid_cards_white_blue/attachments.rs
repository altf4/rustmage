use super::*;
#[test]
fn candletrap_prevents_combat_damage_and_exiles_its_last_bearer() {
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = put(&mut g, p, "Candletrap", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
    cast(&mut g, aura, Some(Target::Card(enemy)));
    settle(&mut g);
    assert!(g.keywords(enemy).contains(Keywords::DEFENDER));
    let life = g.state.players[0].life;
    let mut damage = DamageEvent {
        source: g.damage_source(enemy),
        target: Target::Player(p),
        amount: 2,
        combat: true,
        preventable: true,
    };
    g.apply_damage_batch(&[damage]);
    assert_eq!(g.state.players[0].life, life);
    damage.combat = false;
    g.apply_damage_batch(&[damage]);
    assert_eq!(g.state.players[0].life, life - 2);
    reject(&mut g, activate(aura, 0));
    for name in ["Goldhound", "Bear Cub", "Hill Giant"] {
        put(&mut g, p, name, Zone::Battlefield);
    }
    act(&mut g, activate(aura, 0));
    pay(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert!(!g.keywords(enemy).contains(Keywords::DEFENDER));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
}
#[test]
fn blessed_defiance_rewards_its_exact_friendly_target_dying() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Blessed Defiance", Zone::Hand);
    let friend = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    target_card(&mut g, friend);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, friend), (4, 2));
    assert!(g.keywords(friend).contains(Keywords::LIFELINK));
    let mut blink = g.clone();
    blink.move_object(friend, Zone::Hand);
    blink.move_object(friend, Zone::Battlefield);
    blink.move_object(friend, Zone::Graveyard);
    blink.prepare_triggers();
    settle(&mut blink);
    assert!(tokens(&blink, p, Card(5342)).is_empty());
    g.move_object(friend, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    let spirits = tokens(&g, p, Card(5342));
    assert_eq!(spirits.len(), 1);
    assert_eq!(stats(&g, spirits[0]), (1, 1));
    assert!(g.keywords(spirits[0]).contains(Keywords::FLYING));
}
#[test]
fn borrowed_time_and_cathar_commando_exile_and_return() {
    let p = Player::P0;
    let mut g = scenario(p);
    let borrowed = put(&mut g, p, "Borrowed Time", Zone::Hand);
    let gear = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast(&mut g, borrowed, None);
    resolve_top(&mut g);
    for id in [land, own] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    target_card(&mut g, gear);
    settle(&mut g);
    assert_eq!(g.object_view(gear).zone, Zone::Exile);
    let commando = put(&mut g, p.other(), "Cathar Commando", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, commando, None);
    settle(&mut g);
    assert!(g.keywords(commando).contains(Keywords::FLASH));
    let spare = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    g.state.objects[commando as usize].tapped = true;
    if g.actor() != Some(p.other()) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, activate(commando, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    let mut artifact = g.clone();
    target_card(&mut artifact, spare);
    pay(&mut artifact);
    settle(&mut artifact);
    assert_eq!(artifact.object_view(spare).zone, Zone::Graveyard);
    target_card(&mut g, borrowed);
    pay(&mut g);
    assert_eq!(g.object_view(commando).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(borrowed).zone, Zone::Graveyard);
    assert_eq!(g.object_view(gear).zone, Zone::Battlefield);
}
#[test]
fn cathars_call_grants_the_bearers_controller_the_end_step_trigger() {
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = put(&mut g, p, "Cathar's Call", Zone::Hand);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::VIGILANCE));
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.state.active = p.other();
    g.begin_step(Step::End);
    g.prepare_triggers();
    g.move_object(aura, Zone::Graveyard);
    settle(&mut g);
    assert!(!g.keywords(bear).contains(Keywords::VIGILANCE));
    assert_eq!(tokens(&g, p.other(), Card(5254)).len(), 1);
    assert!(tokens(&g, p, Card(5254)).is_empty());
}
#[test]
fn hedgewitchs_mask_restricts_power_four_blockers() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Hedgewitch's Mask", Zone::Battlefield);
    let bearer = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, activate(gear, 0));
    target_card(&mut g, bearer);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bearer), (3, 2));
    assert!(g.can_block_pair(blocker, bearer));
    g.add_counter(blocker, CounterKind::PlusOne, 1);
    assert!(!g.can_block_pair(blocker, bearer));
    g.move_object(gear, Zone::Graveyard);
    assert!(g.can_block_pair(blocker, bearer));
}
#[test]
fn loyal_gryff_can_rescue_another_creature_at_instant_speed() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let gryff = put(&mut g, p, "Loyal Gryff", Zone::Hand);
    let friend = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    cast(&mut g, gryff, None);
    resolve_top(&mut g);
    resolve_top(&mut g);
    for id in [gryff, foe] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    let mut skip = g.clone();
    act(&mut skip, Action::ChooseOptional { accept: false });
    settle(&mut skip);
    assert_eq!(skip.object_view(friend).zone, Zone::Battlefield);
    let object = g.object_ref(friend);
    act(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.object_view(friend).zone, Zone::Hand);
    assert!(g.keywords(gryff).contains(Keywords::FLYING));
}
#[test]
fn grafted_identity_changes_control_and_locked_in_the_cemetery_checks_threshold() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let food = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    let aura = put(&mut g, p, "Grafted Identity", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    target_card(&mut g, target);
    let object = g.object_ref(food);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(food).zone, Zone::Graveyard);
    assert_eq!(g.object_view(target).controller, p);
    assert_eq!(stats(&g, target), (3, 3));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(g.object_view(target).controller, p.other());
    let a = put(&mut g, p, "Locked in the Cemetery", Zone::Hand);
    for _ in 0..2 {
        put(&mut g, p, "Forest", Zone::Graveyard);
    }
    let mut four = g.clone();
    cast(&mut four, a, Some(Target::Card(target)));
    settle(&mut four);
    assert!(!four.object_view(target).tapped);
    let fifth = put(&mut g, p, "Forest", Zone::Graveyard);
    cast(&mut g, a, Some(Target::Card(target)));
    resolve_top(&mut g);
    let mut lose = g.clone();
    lose.move_object(fifth, Zone::Exile);
    settle(&mut lose);
    assert!(!lose.object_view(target).tapped);
    settle(&mut g);
    assert!(g.object_view(target).tapped);
    g.state.active = p.other();
    g.untap_active_player();
    assert!(g.object_view(target).tapped);
    g.move_object(a, Zone::Graveyard);
    g.untap_active_player();
    assert!(!g.object_view(target).tapped);
}
