use super::*;

fn transition(g: &mut Game, time: DayNight) {
    g.become_day_night(time);
    g.state_based_actions();
    g.prepare_triggers();
}

#[test]
fn suspicious_stowaway_loots_and_its_night_face_draws_on_combat_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let rogue = cast_named(&mut g, p, "Suspicious Stowaway", None);
    settle(&mut g);
    for (time, name, power) in [
        (DayNight::Day, "Suspicious Stowaway", 1),
        (DayNight::Night, "Seafaring Werewolf", 2),
    ] {
        transition(&mut g, time);
        assert_eq!(g.object_view(rogue).card, Card::from_name(name).unwrap());
        assert!(g.keywords(rogue).contains(Keywords::CANT_BE_BLOCKED));
        assert_eq!(stats(&g, rogue), (power, 1));
        damage(&mut g, rogue, Target::Player(p.other()), power, false);
        assert!(g.state.stack.is_empty());
        damage(&mut g, rogue, Target::Player(p.other()), power, true);
        pair(&mut g);
        if time == DayNight::Day {
            choose(&mut g, |a| matches!(a, Action::Discard { .. }));
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p), usize::from(time == DayNight::Night));
    }
}

#[test]
fn baneblade_weakens_all_blockers_and_the_marauder_drains_for_blocker_deaths() {
    let p = Player::P0;
    for time in [DayNight::Day, DayNight::Night] {
        let mut g = scenario(p);
        g.become_day_night(time);
        let wolf = cast_named(&mut g, p, "Baneblade Scoundrel", None);
        settle(&mut g);
        let a = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let b = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        g.state.objects[wolf as usize].summoning_sick = false;
        attack(&mut g, &[wolf]);
        pair(&mut g);
        for blocker in [a, b] {
            act(
                &mut g,
                Action::Block {
                    blocker,
                    attacker: wolf,
                },
            );
        }
        act(&mut g, Action::FinishBlockers);
        settle(&mut g);
        assert_eq!((stats(&g, a), stats(&g, b)), ((1, 1), (1, 1)));
        g.move_object(b, Zone::Graveyard);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            life(&g, p.other()),
            if time == DayNight::Night { 19 } else { 20 }
        );
    }
}

#[test]
fn the_curse_changes_between_an_attached_aura_and_a_lifelinking_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let curse = cast_named(
        &mut g,
        p,
        "Curse of Leeches",
        Some(Target::Player(p.other())),
    );
    settle(&mut g);
    assert_eq!(g.object_view(curse).attached_to_player, Some(p.other()));
    step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.state.active = p.other();
    step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!((life(&g, p), life(&g, p.other())), (21, 19));
    transition(&mut g, DayNight::Night);
    assert_eq!(g.object_view(curse).attached_to_player, None);
    assert_eq!(stats(&g, curse), (4, 4));
    assert!(g.keywords(curse).contains(Keywords::LIFELINK));
    g.become_day_night(DayNight::Day);
    assert!(g.advance_transform_choices());
    act(&mut g, Action::ChooseAuraPlayerAttachment { player: p });
    assert_eq!(g.object_view(curse).attached_to_player, Some(p));
}

#[test]
fn bound_creatures_keep_printed_keywords_and_size_on_both_faces() {
    let p = Player::P0;
    for (front, back, day, night, keyword) in [
        (
            "Shady Traveler",
            "Stalking Predator",
            (2, 3),
            (4, 4),
            Keywords::MENACE,
        ),
        (
            "Harvesttide Infiltrator",
            "Harvesttide Assailant",
            (3, 2),
            (4, 4),
            Keywords::TRAMPLE,
        ),
    ] {
        let mut g = scenario(p);
        let creature = cast_named(&mut g, p, front, None);
        settle(&mut g);
        let original = g.object_ref(creature);
        for (time, name, pt) in [
            (DayNight::Day, front, day),
            (DayNight::Night, back, night),
            (DayNight::Day, front, day),
        ] {
            transition(&mut g, time);
            assert_eq!(g.object_ref(creature), original);
            assert_eq!(g.object_view(creature).card, Card::from_name(name).unwrap());
            assert_eq!(stats(&g, creature), pt);
            assert!(g.keywords(creature).contains(keyword));
        }
    }
}

#[test]
fn every_real_transition_triggers_vandal_damage_or_the_astronomers_optional_discards() {
    let p = Player::P1;
    let mut g = scenario(p);
    cast_named(&mut g, p, "Brimstone Vandal", None);
    settle(&mut g);
    for (time, hp) in [
        (DayNight::Day, 20),
        (DayNight::Night, 19),
        (DayNight::Night, 19),
        (DayNight::Day, 18),
    ] {
        transition(&mut g, time);
        settle(&mut g);
        assert_eq!(life(&g, p.other()), hp);
    }
    let mut g = scenario(p);
    cast_named(&mut g, p, "Obsessive Astronomer", None);
    settle(&mut g);
    let a = put(&mut g, p, "Hill Giant", Zone::Hand);
    let b = put(&mut g, p, "Bear Cub", Zone::Hand);
    transition(&mut g, DayNight::Night);
    pair(&mut g);
    act(&mut g, Action::DeclineEffectPayment);
    assert_eq!(g.hand_count(p), 2);
    transition(&mut g, DayNight::Day);
    pair(&mut g);
    for card in [a, b] {
        act(&mut g, Action::Discard { card });
    }
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(a).zone,
            g.object_view(b).zone,
            g.hand_count(p)
        ),
        (Zone::Graveyard, Zone::Graveyard, 2)
    );
}

#[test]
fn fangblade_activations_and_stormseeker_combat_bonuses_follow_the_current_face() {
    let p = Player::P0;
    for time in [DayNight::Day, DayNight::Night] {
        let night = time == DayNight::Night;
        let mut g = scenario(p);
        g.become_day_night(time);
        let brigand = cast_named(&mut g, p, "Fangblade Brigand", None);
        settle(&mut g);
        let friend = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        act(&mut g, activation(brigand, 0));
        costs(&mut g, &[]);
        settle(&mut g);
        assert_eq!(stats(&g, brigand), if night { (5, 5) } else { (4, 4) });
        assert!(g.keywords(brigand).contains(Keywords::FIRST_STRIKE));
        if night {
            act(&mut g, activation(brigand, 1));
            costs(&mut g, &[]);
            settle(&mut g);
            assert_eq!((stats(&g, friend), stats(&g, enemy)), ((4, 2), (2, 2)));
        } else {
            reject(&mut g, activation(brigand, 1));
        }
        cast_named(&mut g, p, "Reckless Stormseeker", None);
        settle(&mut g);
        step(&mut g, Step::BeginCombat);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        choose_target(&mut g, Target::Card(friend));
        settle(&mut g);
        assert_eq!(stats(&g, friend), if night { (6, 2) } else { (3, 2) });
        assert!(g.keywords(friend).contains(Keywords::HASTE));
        assert_eq!(g.keywords(friend).contains(Keywords::TRAMPLE), night);
    }
}
