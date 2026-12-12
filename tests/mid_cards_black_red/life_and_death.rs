use super::*;

#[test]
fn vampires_check_the_opponents_actual_life_loss() {
    let p = Player::P1;
    for hurt in [false, true] {
        let mut g = scenario(p);
        cast_named(
            &mut g,
            p,
            "Shock",
            Some(Target::Player(if hurt { p.other() } else { p })),
        );
        settle(&mut g);
        let before = (life(&g, p), life(&g, p.other()));
        cast_named(&mut g, p, "Arrogant Outlaw", None);
        settle(&mut g);
        assert_eq!(
            (life(&g, p), life(&g, p.other())),
            if hurt {
                (before.0 + 2, before.1 - 2)
            } else {
                before
            }
        );
        cast_named(&mut g, p, "Bat Whisperer", None);
        settle(&mut g);
        let bats = tokens(&g, p, 5276);
        assert_eq!(bats.len(), usize::from(hurt));
        if let Some(&bat) = bats.first() {
            assert_eq!(stats(&g, bat), (1, 1));
            assert!(g.keywords(bat).contains(Keywords::FLYING));
        }
        let knight = cast_named(&mut g, p, "Mounted Dreadknight", None);
        settle(&mut g);
        assert_eq!(
            g.counter_count(knight, CounterKind::PlusOne),
            u64::from(hurt)
        );
        assert!(g.keywords(knight).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn targeted_spells_apply_to_the_chosen_creature_or_player() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let wing = put(&mut g, p.other(), "Vampire Interloper", Zone::Battlefield);
    cast_named(&mut g, p, "Bladebrand", Some(Target::Card(bear)));
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::DEATHTOUCH));
    assert_eq!(g.hand_count(p), 1);
    g.finish_cleanup();
    assert!(!g.keywords(bear).contains(Keywords::DEATHTOUCH));
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = [6; 6];
    cast_named(&mut g, p, "Blood Pact", Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!((life(&g, p.other()), g.hand_count(p.other())), (18, 2));
    let def = put(&mut g, p, "Defenestrate", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: def });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wing),
        },
    );
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    let original = g.clone();
    cast_named(&mut g, p, "Infernal Grasp", Some(Target::Card(wing)));
    g.state.objects[wing as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    settle(&mut g);
    assert!(g.on_battlefield(wing));
    assert_eq!(life(&g, p), 18);
    let mut ordinary = original;
    cast_named(&mut ordinary, p, "Infernal Grasp", Some(Target::Card(wing)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(wing).zone, Zone::Graveyard);
    assert_eq!(life(&ordinary, p), 18);
}

#[test]
fn vivisection_and_siege_zombie_pay_their_creature_costs() {
    let p = Player::P1;
    let mut g = scenario(p);
    let draw = put(&mut g, p, "Vivisection", Zone::Hand);
    let victim = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: draw });
    let siege = put(&mut g, p, "Siege Zombie", Zone::Battlefield);
    let a = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activation(siege, 0));
    let b = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[b as usize].summoning_sick = true;
    act(&mut g, activation(siege, 0));
    costs(&mut g, &[a, b, siege]);
    for id in [a, b, siege] {
        assert!(g.object_view(id).tapped);
    }
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 19);
    act(&mut g, Action::AnnounceCast { card: draw });
    let enemy = g.object_ref(victim);
    reject(&mut g, Action::ChooseAdditionalCost { object: enemy });
    costs(&mut g, &[a]);
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 3);
}

#[test]
fn zombie_entries_and_the_decayed_end_step_use_their_own_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let champ = cast_named(&mut g, p, "Champion of the Perished", None);
    settle(&mut g);
    let enemy = put(&mut g, p.other(), "Hobbling Zombie", Zone::Hand);
    g.move_object(enemy, Zone::Battlefield);
    g.prepare_triggers();
    resolve(&mut g);
    assert_eq!(g.counter_count(champ, CounterKind::PlusOne), 0);
    let zombie = cast_named(&mut g, p, "Hobbling Zombie", None);
    settle(&mut g);
    assert_eq!(g.counter_count(champ, CounterKind::PlusOne), 1);
    assert!(g.keywords(zombie).contains(Keywords::DEATHTOUCH));
    cast_named(&mut g, p, "Infernal Grasp", Some(Target::Card(zombie)));
    resolve(&mut g);
    let decay = tokens(&g, p, 8111);
    assert_eq!(decay.len(), 1);
    assert_eq!(g.counter_count(champ, CounterKind::PlusOne), 2);
    assert!(g.keywords(decay[0]).contains(Keywords::DECAYED));
    put(
        &mut g,
        p,
        "Jadar, Ghoulcaller of Nephalia",
        Zone::Battlefield,
    );
    step(&mut g, Step::End);
    resolve(&mut g);
    assert_eq!(tokens(&g, p, 8111).len(), 1);
    g.move_object(decay[0], Zone::Exile);
    step(&mut g, Step::End);
    resolve(&mut g);
    assert_eq!(tokens(&g, p, 8111).len(), 1);
    assert_eq!(g.counter_count(champ, CounterKind::PlusOne), 3);
}

#[test]
fn dreadhound_and_occultist_distinguish_creature_mills_and_deaths() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Bear Cub", Zone::Library);
    let b = put(&mut g, p, "Shock", Zone::Library);
    let c = put(&mut g, p, "Hill Giant", Zone::Library);
    cast_named(&mut g, p, "Dreadhound", None);
    resolve(&mut g);
    for id in [a, b, c] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(life(&g, p.other()), 18);
    let novice = put(&mut g, p, "Novice Occultist", Zone::Battlefield);
    g.move_object(novice, Zone::Graveyard);
    g.prepare_triggers();
    resolve(&mut g);
    assert_eq!(
        (life(&g, p), g.hand_count(p), life(&g, p.other())),
        (19, 1, 17)
    );
}

#[test]
fn slaughter_specialist_gives_the_opponent_a_human_and_grows_for_its_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let vampire = cast_named(&mut g, p, "Slaughter Specialist", None);
    settle(&mut g);
    let human = tokens(&g, p.other(), 5254);
    assert_eq!(human.len(), 1);
    assert_eq!(stats(&g, human[0]), (1, 1));
    assert!(tokens(&g, p, 5254).is_empty());
    let friend = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for (id, count) in [(friend, 0), (human[0], 1)] {
        g.move_object(id, Zone::Graveyard);
        g.prepare_triggers();
        resolve(&mut g);
        assert_eq!(g.counter_count(vampire, CounterKind::PlusOne), count);
    }
}

#[test]
fn elementalist_recovers_only_its_owners_spells() {
    let p = Player::P0;
    let mut g = scenario(p);
    let shock = put(&mut g, p, "Shock", Zone::Graveyard);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    cast_named(&mut g, p, "Ardent Elementalist", None);
    pair(&mut g);
    for id in [bear, foreign] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    choose_target(&mut g, Target::Card(shock));
    settle(&mut g);
    assert_eq!(g.object_view(shock).zone, Zone::Hand);
}

#[test]
fn perforator_damages_the_defender_and_festival_crasher_pumps_for_spells() {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Falkenrath Perforator", Zone::Battlefield);
    let crasher = put(&mut g, p, "Festival Crasher", Zone::Battlefield);
    cast_named(&mut g, p, "Bear Cub", None);
    settle(&mut g);
    assert_eq!(stats(&g, crasher), (1, 3));
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(stats(&g, crasher), (3, 3));
    attack(&mut g, &[attacker]);
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 17);
    g.finish_cleanup();
    assert_eq!(stats(&g, crasher), (1, 3));
}

#[test]
fn immolation_changes_the_enchanted_creature_and_harrier_prevents_a_block() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wolf = put(&mut g, p, "Lambholt Harrier", Zone::Battlefield);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let aura = cast_named(&mut g, p, "Immolation", Some(Target::Card(giant)));
    settle(&mut g);
    assert_eq!(stats(&g, giant), (5, 1));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&g, giant), (3, 3));
    act(&mut g, activation(wolf, 0));
    choose_target(&mut g, Target::Card(giant));
    pay(&mut g);
    settle(&mut g);
    attack(&mut g, &[wolf]);
    for _ in 0..6 {
        if g.state.pending == Pending::Blockers {
            break;
        }
        act(&mut g, Action::Pass);
    }
    assert_eq!(g.state.pending, Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            blocker: giant,
            attacker: wolf,
        },
    );
}
