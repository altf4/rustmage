use super::*;

#[test]
fn courier_bat_scavenger_and_bargain_resolve_their_exact_zone_choices() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dead = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    cast_named(&mut g, p, "Courier Bat", None);
    settle(&mut g);
    assert_eq!(g.object_view(dead).zone, Zone::Graveyard);
    cast_named(&mut g, p, "Diregraf Scavenger", None);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Card(other));
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Exile);
    assert_eq!((life_total(&g, p), life_total(&g, p.other())), (22, 18));
    cast_named(&mut g, p, "Courier Bat", None);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Card(dead));
    settle(&mut g);
    assert_eq!(g.object_view(dead).zone, Zone::Hand);
    let tutor_target = put(&mut g, p, "Island", Zone::Library);
    let tops: Vec<_> = (0..13)
        .map(|_| put(&mut g, p, "Mountain", Zone::Library))
        .collect();
    cast_named(&mut g, p, "Demonic Bargain", None);
    pass_pair(&mut g);
    for id in tops {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    act(&mut g, Action::ChooseSearch { card: tutor_target });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(tutor_target).zone, Zone::Hand);
}
#[test]
fn scavenger_and_zombie_drain_once_only_for_exiled_creature_cards() {
    let p = Player::P0;
    for (name, pair) in [
        ("Diregraf Scavenger", false),
        ("Soul-Shackled Zombie", true),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p.other(), "Island", Zone::Graveyard);
        let first = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
        let second = put(&mut game, p.other(), "Hill Giant", Zone::Graveyard);
        let own = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
        cast_named(&mut game, p, name, None);
        pass_pair(&mut game);
        let mut noncreature = game.clone();
        choose_target(&mut noncreature, Target::Card(land));
        settle(&mut noncreature);
        assert_eq!(noncreature.object_view(land).zone, Zone::Exile);
        assert_eq!(
            (
                life_total(&noncreature, p),
                life_total(&noncreature, p.other())
            ),
            (20, 20)
        );
        if pair {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(first),
                },
            );
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(own),
                },
            );
            choose_target(&mut game, Target::Card(second));
            assert_eq!(game.object_view(own).zone, Zone::Graveyard);
        } else {
            choose_target(&mut game, Target::Card(first));
        }
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Exile);
        assert_eq!(
            game.object_view(second).zone,
            if pair { Zone::Exile } else { Zone::Graveyard }
        );
        assert_eq!(
            (life_total(&game, p), life_total(&game, p.other())),
            (22, 18)
        );
    }
}

#[test]
fn dissenter_rider_and_dying_to_serve_distinguish_deaths_tokens_and_discard_batches() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dissenter = put(&mut g, p, "Doomed Dissenter", Zone::Battlefield);
    let rider = put(&mut g, p, "Headless Rider", Zone::Battlefield);
    g.move_object(dissenter, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    let first = tokens(&g, p, ZOMBIE);
    assert_eq!(first.len(), 1);
    assert_eq!(stats(&g, first[0]), (2, 2));
    g.move_object(first[0], Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert!(tokens(&g, p, ZOMBIE).is_empty());
    let zombie = put(&mut g, p, "Undead Butler", Zone::Battlefield);
    g.move_object(zombie, Zone::Graveyard);
    g.prepare_triggers();
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    while !g.state.stack.is_empty() {
        pass_pair(&mut g);
        if g.legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
        {
            act(&mut g, Action::ChooseOptional { accept: false });
        }
    }
    assert_eq!(tokens(&g, p, ZOMBIE).len(), 1);
    g.move_object(rider, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(tokens(&g, p, ZOMBIE).len(), 2);
    put(&mut g, p, "Dying to Serve", Zone::Battlefield);
    for n in [2, 1] {
        let cards: Vec<_> = (0..n)
            .map(|_| put(&mut g, p, "Swamp", Zone::Hand))
            .collect();
        g.discard_batch(&cards, None);
        g.prepare_triggers();
        settle(&mut g);
    }
    let result = tokens(&g, p, ZOMBIE);
    assert_eq!(result.len(), 3);
    assert_eq!(
        result
            .iter()
            .filter(|id| g.object_view(**id).tapped)
            .count(),
        1
    );
}
#[test]
fn dreadfeast_and_skulking_killer_check_live_creatures_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let demon = put(&mut g, p, "Dreadfeast Demon", Zone::Battlefield);
    step(&mut g, Step::End);
    settle(&mut g);
    assert!(tokens(&g, p, Card::from_name("Dreadfeast Demon").unwrap()).is_empty());
    let meat = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    step(&mut g, Step::End);
    pass_pair(&mut g);
    let obj = g.object_ref(demon);
    reject(&mut g, Action::Sacrifice { object: obj });
    let obj = g.object_ref(meat);
    act(&mut g, Action::Sacrifice { object: obj });
    settle(&mut g);
    assert_eq!(g.object_view(meat).zone, Zone::Graveyard);
    let copied = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap();
    assert_eq!(copied.name, "Dreadfeast Demon");
    assert_eq!((copied.power, copied.toughness), (6, 6));
    assert!(copied.keywords.contains(Keywords::FLYING));
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast_named(&mut g, p, "Skulking Killer", None);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Card(bear));
    let mut saved = g.clone();
    put(&mut saved, p.other(), "Hill Giant", Zone::Battlefield);
    settle(&mut saved);
    assert_eq!(stats(&saved, bear), (2, 2));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
}
#[test]
fn butler_and_edgars_awakening_choose_return_targets_after_the_optional_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let grave = put(&mut g, p, "Hill Giant", Zone::Library);
    let n = g.state.players[p.index()].library.len();
    let butler = cast_named(&mut g, p, "Undead Butler", None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), n - 3);
    assert_eq!(g.object_view(grave).zone, Zone::Graveyard);
    g.move_object(butler, Zone::Graveyard);
    g.prepare_triggers();
    pass_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(butler).zone, Zone::Graveyard);
    act(&mut g, Action::ChooseOptional { accept: true });
    choose_target(&mut g, Target::Card(grave));
    settle(&mut g);
    assert_eq!(g.object_view(butler).zone, Zone::Exile);
    assert_eq!(g.object_view(grave).zone, Zone::Hand);
    let target = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let awakening = put(&mut g, p, "Edgar's Awakening", Zone::Hand);
    let mut hard = g.clone();
    cast(&mut hard, awakening, Some(Target::Card(target)));
    settle(&mut hard);
    assert!(hard.on_battlefield(target));
    g.discard_batch(&[awakening], None);
    g.prepare_triggers();
    pass_pair(&mut g);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    choose_target(&mut g, Target::Card(target));
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Hand);
}
#[test]
fn persistent_specimen_and_forebear_pay_from_the_graveyard_and_return_with_different_tap_status() {
    let p = Player::P1;
    let mut g = scenario(p);
    let skeleton = put(&mut g, p, "Persistent Specimen", Zone::Graveyard);
    act(&mut g, activation(skeleton, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(skeleton) && g.object_view(skeleton).tapped);
    let vampire = put(&mut g, p, "Falkenrath Forebear", Zone::Battlefield);
    assert!(
        g.keywords(vampire)
            .contains(Keywords::FLYING.union(Keywords::CANT_BLOCK))
    );
    damage(&mut g, vampire, Target::Player(p.other()), 3, true);
    settle(&mut g);
    let first = tokens(&g, p, BLOOD)[0];
    g.move_object(vampire, Zone::Graveyard);
    reject(&mut g, activation(vampire, 0));
    let second = spawn(&mut g, p, BLOOD, Zone::Battlefield);
    act(&mut g, activation(vampire, 0));
    pay_with(&mut g, &[first, second]);
    settle(&mut g);
    assert!(g.on_battlefield(vampire) && !g.object_view(vampire).tapped);
    assert!(tokens(&g, p, BLOOD).is_empty());
}
#[test]
fn bloodvial_purveyor_counts_defenders_tokens_and_bloodcaster_transforms_and_animates_one() {
    let p = Player::P0;
    let mut g = scenario(p);
    let seller = put(&mut g, p.other(), "Bloodvial Purveyor", Zone::Battlefield);
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
    spawn(&mut g, p.other(), BLOOD, Zone::Battlefield);
    g.state.active = p.other();
    g.state.priority = p.other();
    declared_attack(&mut g, &[seller]);
    settle(&mut g);
    assert_eq!(stats(&g, seller), (6, 6));
    let mut g = scenario(p);
    let wizard = put(&mut g, p, "Voldaren Bloodcaster", Zone::Battlefield);
    for _ in 0..4 {
        spawn(&mut g, p, BLOOD, Zone::Battlefield);
    }
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.move_object(bear, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(wizard).name, "Bloodbat Summoner");
    assert_eq!(stats(&g, wizard), (3, 3));
    let blood = tokens(&g, p, BLOOD)[0];
    let foreign = spawn(&mut g, p.other(), BLOOD, Zone::Battlefield);
    step(&mut g, Step::BeginCombat);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    choose_target(&mut g, Target::Card(blood));
    settle(&mut g);
    g.finish_cleanup();
    let bat = g.object_view(blood);
    assert_eq!((bat.power, bat.toughness, bat.colors), (2, 2, 4));
    assert!(
        bat.has_subtype("Blood")
            && bat.has_subtype("Bat")
            && bat
                .keywords
                .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
}
#[test]
fn fangs_and_grooms_finerey_follow_the_current_creature_type_and_gowns_attachment() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast_named(&mut g, p, "Gift of Fangs", Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (1, 1));
    g.add_characteristics_to(
        &[g.object_ref(bear)],
        CharacteristicAddition {
            card_types: 0,
            creature_types: &["Vampire"],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
    assert_eq!(stats(&g, bear), (5, 5));
    let finery = put(&mut g, p, "Groom's Finery", Zone::Battlefield);
    act(&mut g, activation(finery, 0));
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (7, 5));
    let gown = put(&mut g, p.other(), "Bride's Gown", Zone::Battlefield);
    let wearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[gown as usize].attached_to = Some(g.object_ref(wearer));
    assert_eq!(stats(&g, bear), (7, 7));
    assert!(g.keywords(bear).contains(Keywords::DEATHTOUCH));
    let mut blanked = g.clone();
    cast_named(
        &mut blanked,
        p,
        "Tamiyo's Compleation",
        Some(Target::Card(finery)),
    );
    pass_pair(&mut blanked);
    assert_eq!(
        blanked.state.objects[finery as usize].attached_to,
        Some(blanked.object_ref(bear))
    );
    // Ability loss on the Equipment is applied before its dependent grant (CR 613.8).
    assert_eq!(stats(&blanked, bear), (5, 5));
    assert!(!blanked.keywords(bear).contains(Keywords::DEATHTOUCH));
    settle(&mut blanked);
    assert_eq!(blanked.state.objects[finery as usize].attached_to, None);
    assert_eq!(stats(&blanked, bear), (5, 5));
    assert!(!blanked.keywords(bear).contains(Keywords::DEATHTOUCH));
    g.move_object(gown, Zone::Graveyard);
    assert_eq!(stats(&g, bear), (7, 5));
}
#[test]
fn toxrill_counters_enemy_creatures_creates_slugs_from_their_deaths_and_can_sacrifice_itself() {
    let p = Player::P0;
    let mut g = scenario(p);
    let slug = put(&mut g, p, "Toxrill, the Corrosive", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    for n in 1..=2 {
        step(&mut g, Step::End);
        settle(&mut g);
        assert_eq!(g.counter_count(slug, CounterKind::Slime), 0);
        if n == 1 {
            assert_eq!(stats(&g, bear), (1, 1));
            assert_eq!(g.counter_count(bear, CounterKind::Slime), 1);
        }
    }
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    let tiny = tokens(&g, p, Card::from_catalogue_id(7801));
    assert_eq!(tiny.len(), 1);
    assert_eq!(stats(&g, tiny[0]), (1, 1));
    let before = g.hand_count(p);
    act(&mut g, activation(slug, 0));
    pay_with(&mut g, &[slug]);
    settle(&mut g);
    assert_eq!(g.object_view(slug).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), before + 1);
}

#[test]
fn headless_rider_sees_nontoken_zombie_permanents_while_bloodcaster_requires_another_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Headless Rider", Zone::Battlefield);
    put(&mut g, p, "Voldaren Bloodcaster", Zone::Battlefield);
    let own = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Firdoch Core", Zone::Battlefield);
    assert!(g.has_subtype(own, "Zombie"));
    assert_eq!(g.object_view(own).kinds & 1, 0);
    g.move_object(foe, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert!(tokens(&g, p, ZOMBIE).is_empty());
    g.move_object(own, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(tokens(&g, p, ZOMBIE).len(), 1);
    assert!(tokens(&g, p, BLOOD).is_empty());
}
#[test]
fn unanimated_kindred_counts_as_a_wolf_werewolf_vampire_and_human() {
    let p = Player::P1;
    let mut g = scenario(p);
    let wolf = put(&mut g, p, "Hungry Ridgewolf", Zone::Battlefield);
    let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert_eq!(stats(&g, wolf), (3, 2));
    assert!(g.keywords(wolf).contains(Keywords::TRAMPLE));
    let rune = put(&mut g, p, "Runebound Wolf", Zone::Battlefield);
    act(&mut g, activation(rune, 0));
    choose_target(&mut g, Target::Player(p.other()));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 17);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast_named(&mut g, p, "Dominating Vampire", None);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Card(bear));
    let mut below = g.clone();
    below.move_object(core, Zone::Graveyard);
    settle(&mut below);
    assert_eq!(below.object_view(bear).controller, p.other());
    settle(&mut g);
    assert_eq!(g.object_view(bear).controller, p);
    let mark = put(&mut g, p, "Markov Retribution", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: mark });
    act(&mut g, Action::ChooseMode { mode: 1 });
    choose_target(&mut g, Target::Card(core));
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).damage, 0);
    let mut g = scenario(p);
    let traveler = put(&mut g, p, "Innocent Traveler", Zone::Battlefield);
    let core = put(&mut g, p.other(), "Firdoch Core", Zone::Battlefield);
    step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!(g.object_view(traveler).name, "Malicious Invader");
    assert_eq!(stats(&g, traveler), (5, 3));
    g.move_object(core, Zone::Hand);
    assert_eq!(stats(&g, traveler), (3, 3));
}
