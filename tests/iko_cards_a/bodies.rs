use super::*;

#[test]
fn flash_bodies_respond_then_block_and_apply_entry_replacements_before_lethal_checks() {
    let p = Player::P1;
    for (name, payment, doubling, body, plus, subtype) in [
        (
            "Adaptive Shimmerer",
            [0, 0, 0, 0, 0, 5],
            false,
            (3, 3),
            3,
            "Insect",
        ),
        (
            "Adaptive Shimmerer",
            [0, 0, 0, 0, 0, 5],
            true,
            (6, 6),
            6,
            "Insect",
        ),
        ("Crystacean", [0, 1, 0, 0, 0, 3], false, (1, 6), 0, "Crab"),
    ] {
        let mut g = scenario(p.other());
        let attacker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        if doubling {
            put(&mut g, p, "Doubling Season", Zone::Battlefield);
        }
        let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
        let id = hand(&mut g, p, name);
        declare(&mut g, &[attacker]);
        cast(&mut g, spell, Some(Target::Player(p)));
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = payment;
        cast(&mut g, id, None);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        pass_pair(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Stack);
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert!(g.object_view(id).has_subtype(subtype));
        assert_eq!(stats(&g, id), body, "{name}");
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), plus, "{name}");
        settle(&mut g);
        pass_pair(&mut g);
        act(
            &mut g,
            Action::Block {
                blocker: id,
                attacker,
            },
        );
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |game| game.state.step == Step::Main2);
        assert_eq!(g.object_view(id).damage, 2);
        assert_eq!(g.state.players[p.index()].life, STARTING_LIFE - 2);
    }
}

#[test]
fn a_power_four_target_is_rechecked_before_exile() {
    let p = Player::P0;
    let mut g = scenario(p);
    let smaller = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let larger = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(larger, CounterKind::PlusOne, 1);
    let banish = hand(&mut g, p, "Blade Banish");
    let shrink = put(&mut g, p.other(), "Disfigure", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 3];
    act(&mut g, Action::AnnounceCast { card: banish });
    reject(&mut g, target(smaller));
    act(&mut g, target(larger));
    complete(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let mut saved = g.clone();
    act(&mut saved, Action::Pass);
    cast(&mut saved, shrink, Some(Target::Card(larger)));
    settle(&mut saved);
    assert_eq!(saved.object_view(larger).zone, Zone::Battlefield);
    assert_eq!(stats(&saved, larger), (2, 2));
    settle(&mut g);
    assert_eq!(g.object_view(larger).zone, Zone::Exile);
}

#[test]
fn officer_must_be_ready_and_tapping_is_an_upfront_cost() {
    let p = Player::P1;
    let mut g = scenario(p);
    let officer = deploy(&mut g, "Checkpoint Officer", [1, 0, 0, 0, 0, 1]);
    assert_eq!(stats(&g, officer), (1, 2));
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, activate(officer));
    g.state.objects[officer as usize].summoning_sick = false;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activate(officer));
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, activate(officer));
    let mut friendly = g.clone();
    let own = put(&mut friendly, p, "Hill Giant", Zone::Battlefield);
    act(&mut friendly, target(own));
    complete(&mut friendly);
    settle(&mut friendly);
    assert!(friendly.object_view(own).tapped);
    act(&mut g, target(victim));
    complete(&mut g);
    assert!(g.object_view(officer).tapped);
    assert!(!g.object_view(victim).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.object_view(officer).tapped);
    assert!(!stale.object_view(victim).tapped);
    settle(&mut g);
    assert!(g.object_view(victim).tapped);
}

fn soldier(g: &Game, id: CardId, p: Player) {
    let token = g.object_view(id);
    assert!(token.is_token() && token.has_subtype("Human") && token.has_subtype("Soldier"));
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 1));
    assert_eq!(
        (token.controller, token.zone, token.tapped),
        (p, Zone::Battlefield, false)
    );
}

#[test]
fn a_marshals_recruit_and_its_commander_can_both_pay_lockdown_on_entry() {
    let p = Player::P0;
    let mut g = scenario(p);
    let marshal = deploy(&mut g, "Daysquad Marshal", [1, 0, 0, 0, 0, 3]);
    assert_eq!(stats(&g, marshal), (3, 3));
    assert_eq!(g.state.objects.len(), marshal as usize + 2);
    let recruit = marshal + 1;
    soldier(&g, recruit, p);
    let other = field(&mut g, p.other(), "Checkpoint Officer");
    let cat = field(&mut g, p, "Garrison Cat");
    let lockdown = deploy(&mut g, "Sanctuary Lockdown", [1, 0, 0, 0, 0, 2]);
    assert_eq!(stats(&g, marshal), (4, 4));
    assert_eq!(stats(&g, recruit), (2, 2));
    assert_eq!(stats(&g, cat), (1, 1));
    assert_eq!(stats(&g, other), (1, 2));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    g.state.objects[recruit as usize].tapped = true;
    reject(&mut g, activate(lockdown));
    g.state.objects[recruit as usize].tapped = false;
    act(&mut g, activate(lockdown));
    reject(&mut g, target(marshal));
    act(&mut g, target(other));
    for wrong in [cat, other] {
        let object = g.object_ref(wrong);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let first = Action::ChooseAdditionalCost {
        object: g.object_ref(recruit),
    };
    act(&mut g, first.clone());
    reject(&mut g, first);
    let object = g.object_ref(marshal);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(marshal).tapped && g.object_view(recruit).tapped);
    assert!(!g.object_view(other).tapped);
    let mut stale = g.clone();
    stale.move_object(other, Zone::Hand);
    settle(&mut stale);
    assert!(stale.object_view(marshal).tapped && stale.object_view(recruit).tapped);
    g.move_object(lockdown, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, marshal), (3, 3));
    assert_eq!(stats(&g, recruit), (1, 1));
    assert!(g.object_view(other).tapped);
}

#[test]
fn garrison_cat_only_supplies_a_soldier_on_death() {
    let p = Player::P1;
    let mut g = scenario(p);
    let cat = deploy(&mut g, "Garrison Cat", [1, 0, 0, 0, 0, 0]);
    assert_eq!(stats(&g, cat), (1, 1));
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let count = g.state.objects.len();
    let mut exile = g.clone();
    exile.move_object(cat, Zone::Exile);
    exile.prepare_triggers();
    settle(&mut exile);
    assert_eq!(exile.state.objects.len(), count);
    cast(&mut g, shock, Some(Target::Card(cat)));
    settle(&mut g);
    assert_eq!(g.object_view(cat).zone, Zone::Graveyard);
    assert_eq!(g.state.objects.len(), count + 1);
    soldier(&g, count as CardId, p);
}

#[test]
fn arrow_marks_four_on_either_combatant_but_cannot_target_an_idle_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = field(&mut g, p, "Crystacean");
    let blocker = field(&mut g, p.other(), "Crystacean");
    let idle = field(&mut g, p.other(), "Crystacean");
    let arrow = hand(&mut g, p, "Divine Arrow");
    declare(&mut g, &[attacker]);
    pass_pair(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceCast { card: arrow });
    reject(&mut g, target(idle));
    for (recipient, other) in [(attacker, blocker), (blocker, attacker)] {
        let mut branch = g.clone();
        act(&mut branch, target(recipient));
        complete(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(recipient).damage, 4);
        assert_eq!(branch.object_view(other).damage, 0);
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn the_two_cats_have_different_survival_and_combat_profiles() {
    let p = Player::P0;
    let mut g = scenario(p);
    let serval = deploy(&mut g, "Maned Serval", [1, 0, 0, 0, 0, 1]);
    let sabertooth = deploy(&mut g, "Savai Sabertooth", [1, 0, 0, 0, 0, 1]);
    assert_eq!(stats(&g, serval), (1, 4));
    assert_eq!(stats(&g, sabertooth), (3, 1));
    assert!(g.keywords(serval).contains(Keywords::VIGILANCE));
    assert!(!g.object_view(sabertooth).card.has_rules_abilities());
    for id in [serval, sabertooth] {
        assert!(g.object_view(id).has_subtype("Cat"));
        g.state.objects[id as usize].summoning_sick = false;
    }
    declare(&mut g, &[serval, sabertooth]);
    assert!(!g.object_view(serval).tapped && g.object_view(sabertooth).tapped);
    next_main(&mut g);
    let burn = put(&mut g, p.other(), "End the Festivities", Zone::Hand);
    g.state.players[p.other().index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, burn, None);
    settle(&mut g);
    assert_eq!(g.object_view(sabertooth).zone, Zone::Graveyard);
    assert_eq!(g.object_view(serval).damage, 1);
    let attacker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    declare(&mut g, &[attacker]);
    pass_pair(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: serval,
        },
    );
}

#[test]
fn glimmerbell_untaps_itself_even_when_sick_and_can_stay_attacking() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bell = deploy(&mut g, "Glimmerbell", [0, 1, 0, 0, 0, 1]);
    assert_eq!(stats(&g, bell), (1, 3));
    assert!(g.keywords(bell).contains(Keywords::FLYING));
    let other = field(&mut g, p, "Glimmerbell");
    g.state.objects[other as usize].tapped = true;
    g.state.objects[bell as usize].tapped = true;
    for attacking in [false, true] {
        if attacking {
            g.state.objects[bell as usize].summoning_sick = false;
            declare(&mut g, &[bell]);
        }
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
        act(&mut g, activate(bell));
        complete(&mut g);
        assert!(g.object_view(bell).tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert!(!g.object_view(bell).tapped);
        assert_eq!(g.object_view(bell).attacking, attacking);
        assert!(g.object_view(other).tapped);
    }
}

#[test]
fn tiger_limits_the_boost_to_our_human_and_rechecks_the_target() {
    let p = Player::P1;
    let mut g = scenario(p);
    let ally = field(&mut g, p, "Checkpoint Officer");
    let foreign = field(&mut g, p.other(), "Checkpoint Officer");
    let tiger = hand(&mut g, p, "Patagia Tiger");
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 4];
    cast(&mut g, tiger, None);
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.keywords(tiger).contains(Keywords::FLYING));
    assert_eq!(stats(&g, tiger), (3, 4));
    reject(&mut g, target(foreign));
    reject(&mut g, target(tiger));
    act(&mut g, target(ally));
    complete(&mut g);
    let mut stolen = g.clone();
    stolen.state.objects[ally as usize].controller = p.other();
    settle(&mut stolen);
    assert_eq!(stats(&stolen, ally), (1, 2));
    settle(&mut g);
    assert_eq!(stats(&g, ally), (3, 4));
    next_main(&mut g);
    assert_eq!(stats(&g, ally), (1, 2));
}

#[test]
fn sergeant_counts_other_humans_only_at_resolution_including_idle_allies() {
    let p = Player::P0;
    let mut g = scenario(p);
    let sergeant = deploy(&mut g, "Perimeter Sergeant", [1, 0, 0, 0, 0, 2]);
    g.state.objects[sergeant as usize].summoning_sick = false;
    let attacker = field(&mut g, p, "Checkpoint Officer");
    let idle = field(&mut g, p, "Checkpoint Officer");
    let foreign = field(&mut g, p.other(), "Checkpoint Officer");
    let cat = field(&mut g, p, "Maned Serval");
    declare(&mut g, &[sergeant, attacker]);
    let early = field(&mut g, p, "Checkpoint Officer");
    settle(&mut g);
    let late = field(&mut g, p, "Checkpoint Officer");
    for id in [attacker, idle, early] {
        assert_eq!(stats(&g, id), (2, 2));
    }
    assert_eq!(stats(&g, sergeant), (3, 2));
    assert_eq!(stats(&g, late), (1, 2));
    assert_eq!(stats(&g, foreign), (1, 2));
    assert_eq!(stats(&g, cat), (1, 4));
    next_main(&mut g);
    assert_eq!(stats(&g, idle), (1, 2));
    assert_eq!(g.state.players[p.other().index()].life, STARTING_LIFE - 5);
}

#[test]
fn spontaneous_flight_leaves_the_keyword_counter_after_the_bonus_expires() {
    let p = Player::P1;
    let mut g = scenario(p);
    let recipient = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = hand(&mut g, p, "Spontaneous Flight");
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    cast(&mut g, spell, Some(Target::Card(recipient)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, recipient), (4, 4));
    assert_eq!(g.counter_count(recipient, CounterKind::Flying), 1);
    next_main(&mut g);
    assert_eq!(stats(&g, recipient), (2, 2));
    assert!(g.keywords(recipient).contains(Keywords::FLYING));
    g.remove_all_counters(recipient);
    assert!(!g.keywords(recipient).contains(Keywords::FLYING));
}
