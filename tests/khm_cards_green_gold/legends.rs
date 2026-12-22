use super::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;

const ESIKA: &str = "Esika, God of the Tree // The Prismatic Bridge";
fn own_step(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.give_priority();
    g.prepare_triggers();
}
fn step_selection(g: &mut Game, chosen: CardId) {
    for _ in 0..16 {
        if g.on_battlefield(chosen) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishLibrarySelection
            ) || matches!(a,Action::SelectLibrary{card}if *card==chosen)
        });
    }
    panic!("the chosen card did not enter");
}

#[test]
fn esika_grants_mana_and_vigilance_only_to_other_friendly_legendary_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let god = put(&mut g, p, ESIKA, Zone::Battlefield);
    let legend = put(&mut g, p, "Aegar, the Freezing Flame", Zone::Battlefield);
    let common = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut g,
        p.other(),
        "Aegar, the Freezing Flame",
        Zone::Battlefield,
    );
    for id in [god, legend] {
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    }
    for id in [common, enemy] {
        assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
    }
    let mana = [0, 1, 0, 0, 0, 0];
    let choose_mana = |id| Action::TapGrantedMana {
        card: id,
        grantor: g.object_ref(god),
        production: mana,
    };
    let valid = choose_mana(legend);
    let invalid = choose_mana(common);
    reject(&mut g, invalid);
    let before = g.state.players[p.index()].mana[1];
    act(&mut g, valid);
    choose(
        &mut g,
        |a| matches!(a,Action::ActivateMana{card,production,..}if *card==god&&*production==mana),
    );
    assert_eq!(g.state.players[p.index()].mana[1], before + 2);
    assert!(g.object_view(god).tapped && g.object_view(legend).tapped);
}

#[test]
fn prismatic_bridge_back_face_reveals_until_the_first_creature_or_planeswalker() {
    let p = Player::P1;
    for hit in ["Grizzly Bears", "Liliana of the Veil"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, ESIKA, Zone::Hand);
        act(&mut g, Action::AnnounceBack { card: source });
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(source).card, Card::from_catalogue_id(9160));
        let untouched = put(&mut g, p, "Hill Giant", Zone::Library);
        let target = put(&mut g, p, hit, Zone::Library);
        let land = put(&mut g, p, "Forest", Zone::Library);
        let instant = put(&mut g, p, "Opt", Zone::Library);
        own_step(&mut g, Step::Upkeep);
        step_selection(&mut g, target);
        settle(&mut g);
        assert_eq!(g.top_library_card(p), Some(untouched));
        let lib = &g.state.players[p.index()].library;
        assert!(lib[..2].contains(&land) && lib[..2].contains(&instant));
    }
}

#[test]
fn old_growth_troll_returns_as_an_aura_and_the_chosen_forest_gains_both_alternatives() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Old-Growth Troll", Zone::Battlefield);
    let host = put(&mut g, p, "Forest", Zone::Battlefield);
    let wrong = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    assert_eq!(stats(&g, body), (4, 4));
    assert!(g.keywords(body).contains(Keywords::TRAMPLE));
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(body)));
    let attach = Action::ChooseAuraAttachment {
        object: g.object_ref(host),
    };
    reach(&mut g, &attach);
    let illegal = Action::ChooseAuraAttachment {
        object: g.object_ref(wrong),
    };
    reject(&mut g, illegal);
    act(&mut g, attach);
    settle(&mut g);
    assert_eq!(g.object_view(body).attached_to, Some(g.object_ref(host)));
    assert!(!g.is_creature(body));
    let mana = Action::TapGrantedMana {
        card: host,
        grantor: g.object_ref(body),
        production: [0, 0, 0, 0, 2, 0],
    };
    // A tapped Aura cannot help the Pollinator, but its Forest still makes GG.
    let mut payment = g.clone();
    payment.state.objects[body as usize].tapped = true;
    payment.state.players[p.index()].mana = [0; 6];
    let mut graveyard = payment.clone();
    let tender = put(&mut graveyard, p, "Molt Tender", Zone::Battlefield);
    graveyard.state.objects[tender as usize].tapped = true;
    put(&mut graveyard, p, "Mirran Safehouse", Zone::Graveyard);
    put(&mut payment, p, "Gene Pollinator", Zone::Battlefield);
    for mut payment in [payment, graveyard] {
        let card = put(&mut payment, p, "Nature's Rhythm", Zone::Hand);
        act(&mut payment, Action::AnnounceCast { card });
        act(&mut payment, Action::ChooseX { value: 0 });
        act(&mut payment, mana.clone());
        pay(&mut payment);
        assert_eq!(payment.object_view(card).zone, Zone::Stack);
    }

    let mut branch = g.clone();
    let before = branch.state.players[p.index()].mana[4];
    act(&mut branch, mana);
    assert_eq!(branch.state.players[p.index()].mana[4], before + 2);
    let activate = Action::AnnounceReturnedAuraAbility {
        grantor: g.object_ref(body),
    };
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, activate);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    let token = &creature_tokens(&g, p, 9302)[0];
    assert!(token.tapped && token.keywords.contains(Keywords::TRAMPLE));
    assert_eq!((token.power, token.toughness), (4, 4));
}

#[test]
fn moritte_copies_a_controlled_permanent_and_only_a_creature_copy_receives_counters_and_changeling()
{
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let card = enter(&mut g, p, "Moritte of the Frost");
    let wrong = Action::ChooseEntryCopy {
        object: Some(g.object_ref(rival)),
    };
    reject(&mut g, wrong);
    for id in [bear, forest] {
        let mut branch = g.clone();
        let object = Some(branch.object_ref(id));
        act(&mut branch, Action::ChooseEntryCopy { object });
        settle(&mut branch);
        assert!(branch.legendary(card) && branch.snow(card));
        assert_eq!(
            branch.counter_count(card, CounterKind::PlusOne),
            if id == bear { 2 } else { 0 }
        );
        assert_eq!(branch.has_subtype(card, "God"), id == bear);
        if id == bear {
            assert_eq!(stats(&branch, card), (4, 4));
        } else {
            assert!(branch.has_subtype(card, "Forest"));
        }
    }
    act(&mut g, Action::ChooseEntryCopy { object: None });
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn aegar_draws_only_when_an_opposing_creature_receives_excess_damage_from_a_qualified_history() {
    let p = Player::P0;
    for (owner, victim, draw) in [
        (p.other(), "Llanowar Elves", 1),
        (p.other(), "Grizzly Bears", 0),
        (p, "Llanowar Elves", 0),
    ] {
        let mut g = scenario(p);
        let aegar = put(&mut g, p, "Aegar, the Freezing Flame", Zone::Battlefield);
        let target = put(&mut g, owner, victim, Zone::Battlefield);
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(target)));
        settle(&mut g);
        assert_eq!(stats(&g, aegar), (3, 3));
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draw);
    }
}

#[test]
fn vorinclex_replaces_counters_according_to_who_places_them_even_on_opposing_creatures() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let praetor = put(&mut g, p, "Vorinclex, Monstrous Raider", Zone::Battlefield);
    assert!(
        g.keywords(praetor)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    for placer in [p, q] {
        let mut branch = g.clone();
        let target = put(&mut branch, placer.other(), "Hill Giant", Zone::Battlefield);
        branch.state.active = placer;
        branch.state.priority = placer;
        let source = enter(&mut branch, placer, "Guardian Gladewalker");
        choose_target(&mut branch, Target::Card(target));
        settle(&mut branch);
        assert_eq!(
            branch.counter_count(target, CounterKind::PlusOne),
            if placer == p { 2 } else { 0 }
        );
        assert!(branch.on_battlefield(source));
    }
}

#[test]
fn sarulf_counts_opposing_departures_then_pays_all_counters_for_an_optional_upkeep_sweep() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wolf = put(&mut g, p, "Sarulf, Realm Eater", Zone::Battlefield);
    for name in ["Forest", "Grizzly Bears"] {
        let card = put(&mut g, p.other(), name, Zone::Battlefield);
        g.move_object(card, Zone::Graveyard);
        g.prepare_triggers();
        settle(&mut g);
    }
    let own = put(&mut g, p, "Forest", Zone::Battlefield);
    g.move_object(own, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.counter_count(wolf, CounterKind::PlusOne), 2);
    let small = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    own_step(&mut g, Step::Upkeep);
    let yes = Action::ChooseOptional { accept: true };
    reach(&mut g, &yes);
    let mut no = g.clone();
    act(&mut no, Action::ChooseOptional { accept: false });
    settle(&mut no);
    assert!(no.on_battlefield(small));
    assert_eq!(no.counter_count(wolf, CounterKind::PlusOne), 2);
    act(&mut g, yes);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Exile);
    assert_eq!(g.counter_count(wolf, CounterKind::PlusOne), 0);
    assert!(g.on_battlefield(wolf) && g.on_battlefield(big) && g.on_battlefield(land));
}

#[test]
fn kardur_requires_the_opponents_new_arrivals_to_attack_and_drains_for_each_attacking_death() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let demon = enter(&mut g, p, "Kardur, Doomscourge");
    settle(&mut g);
    let enemy = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    g.state.active = q;
    g.begin_step(Step::Attackers);
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: enemy });
    act(&mut g, Action::FinishAttackers);
    g.move_object(enemy, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[q.index()].life
        ),
        (21, 19)
    );
    assert!(g.on_battlefield(demon));
}

#[test]
fn kardur_compels_a_single_legal_attack_across_the_assignment_boundary() {
    let p = Player::P0;
    let q = p.other();
    let mut base = scenario(p);
    enter(&mut base, p, "Kardur, Doomscourge");
    settle(&mut base);
    for (lands, owner) in [(62, p), (63, p), (96, q)] {
        let mut g = base.clone();
        for _ in 0..lands {
            put(&mut g, owner, "Forest", Zone::Battlefield);
        }
        let enemy = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        g.state.active = q;
        g.begin_step(Step::Attackers);
        g.state.pending = Pending::Attackers;
        assert!(g.attacks_each_combat(enemy));
        let actions = g.legal_actions();
        assert!(!actions.contains(&Action::FinishAttackers), "{lands} lands");
        reject(&mut g, Action::FinishAttackers);
        let mut tapped = g.clone();
        tapped.state.objects[enemy as usize].tapped = true;
        act(&mut tapped, Action::FinishAttackers);

        let action = Action::Attack { card: enemy };
        let index = actions.iter().position(|a| *a == action).unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(q, g.revision(), index).unwrap();
        act(&mut g, action);
        assert_eq!(g.snapshot(), indexed.snapshot());
        act(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn maja_pumps_only_other_controlled_creatures_and_makes_a_warrior_for_its_controllers_land() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let maja = enter(&mut g, p, "Maja, Bretagard Protector");
    assert_eq!(stats(&g, maja), (2, 3));
    assert_eq!(stats(&g, bear), (3, 3));
    assert_eq!(stats(&g, rival), (2, 2));
    let land = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    settle(&mut g);
    let token = creature_tokens(&g, p, 9295)[0].id;
    assert_eq!(stats(&g, token), (2, 2));
    g.move_object(maja, Zone::Graveyard);
    assert_eq!(stats(&g, token), (1, 1));
    assert!(g.has_subtype(token, "Warrior"));
}

#[test]
fn koll_returns_only_a_dying_equipped_nontoken_and_bonuses_only_equipped_or_enchanted_tokens() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Koll, the Forgemaster", Zone::Battlefield);
    let mentor = enter(&mut g, p, "Elderleaf Mentor");
    settle(&mut g);
    let token = creature_tokens(&g, p, 5310)[0].id;
    let gear = put(&mut g, p, "Trickster's Talisman", Zone::Battlefield);
    for target in [token, mentor] {
        act(&mut g, activation(gear, 0));
        choose_target(&mut g, Target::Card(target));
        pay(&mut g);
        settle(&mut g);
        if target == token {
            assert_eq!(stats(&g, token), (3, 3));
        } else {
            assert_eq!(stats(&g, token), (1, 1));
            assert_eq!(stats(&g, mentor), (4, 3));
        }
    }
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(mentor)));
    settle(&mut g);
    assert_eq!(g.object_view(mentor).zone, Zone::Hand);
    let plain = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.move_object(plain, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(plain).zone, Zone::Graveyard);
}

#[test]
fn vega_draws_only_for_its_controllers_nonhand_cast() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bird = put(&mut g, p, "Vega, the Watcher", Zone::Battlefield);
    assert!(g.keywords(bird).contains(Keywords::FLYING));
    let hand = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, hand, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    let exile = put(&mut g, p, "Hill Giant", Zone::Exile);
    g.grant_exile_play_permission(p, g.object_ref(exile), false);
    act(&mut g, Action::AnnounceExile { card: exile });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(exile));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn cosmos_elixir_uses_the_life_total_at_resolution_and_works_on_its_controllers_end_step() {
    let p = Player::P0;
    for (life, final_life, draws) in [(19, 21, 0), (20, 22, 0), (21, 21, 1)] {
        let mut g = scenario(p);
        put(&mut g, p, "Cosmos Elixir", Zone::Battlefield);
        own_step(&mut g, Step::End);
        g.state.players[p.index()].life = life;
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, final_life);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draws);
    }
}
