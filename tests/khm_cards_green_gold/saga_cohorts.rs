use super::*;

#[test]
fn arni_fights_only_the_opposing_target_then_adds_mana_counters_and_greatest_power_life() {
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let s = enter(&mut g, p, "Arni Slays the Troll");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    let mut decline = g.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(bear).damage, 0);
    choose_target(&mut g, Target::Card(bear));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(giant).damage, 2);
    chapter(&mut g, s);
    let before = g.state.players[p.index()].mana[3];
    choose_target(&mut g, Target::Card(giant));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana[3], before + 1);
    assert_eq!(g.counter_count(giant, CounterKind::PlusOne), 2);
    chapter(&mut g, s);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 25);
}

#[test]
fn ascent_redirects_to_each_chosen_recipient_and_returns_a_flying_angel_warrior() {
    let p = Player::P0;
    let mut g = scenario(p);
    let shield = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let friend = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let fallen = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let s = enter(&mut g, p, "Ascent of the Worthy");
    passes(&mut g);
    let illegal = effect_object(&g, enemy);
    reject(&mut g, illegal);
    let first = effect_object(&g, shield);
    act(&mut g, first);
    settle(&mut g);
    let bolt = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Card(friend)));
    settle(&mut g);
    assert_eq!(g.object_view(friend).damage, 0);
    assert_eq!(g.object_view(shield).damage, 2);
    chapter(&mut g, s);
    passes(&mut g);
    let second = effect_object(&g, friend);
    act(&mut g, second);
    settle(&mut g);
    assert!(
        g.observe(p)
            .creature_damage_redirections
            .iter()
            .any(|r| r.recipient.card == friend)
    );
    chapter(&mut g, s);
    choose_target(&mut g, Target::Card(fallen));
    settle(&mut g);
    assert_eq!(g.object_view(fallen).zone, Zone::Battlefield);
    assert!(
        g.has_subtype(fallen, "Giant")
            && g.has_subtype(fallen, "Angel")
            && g.has_subtype(fallen, "Warrior")
    );
    assert_eq!(g.counter_count(fallen, CounterKind::Flying), 1);
}

#[test]
fn bretagard_makes_two_named_tokens_then_copies_distinct_names_as_one_event() {
    let p = Player::P1;
    let mut g = scenario(p);
    let s = enter(&mut g, p, "Battle for Bretagard");
    settle(&mut g);
    let human = creature_tokens(&g, p, 9295)[0].id;
    assert_eq!(stats(&g, human), (1, 1));
    chapter(&mut g, s);
    settle(&mut g);
    let elf = creature_tokens(&g, p, 5310)[0].id;
    chapter(&mut g, s);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishEffectChoice);
    settle(&mut decline);
    assert_eq!(creature_tokens(&decline, p, 5310).len(), 1);
    for id in [human, elf] {
        let choose = effect_object(&g, id);
        act(&mut g, choose);
    }
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(creature_tokens(&g, p, 9295).len(), 2);
    assert_eq!(creature_tokens(&g, p, 5310).len(), 2);
}

#[test]
fn frost_and_fire_spares_giants_scries_three_and_observes_only_large_actual_spells() {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 6);
    let s = enter(&mut g, p, "Battle of Frost and Fire");
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 0);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
    chapter(&mut g, s);
    passes(&mut g);
    scry(&mut g, p, 3);
    settle(&mut g);
    chapter(&mut g, s);
    settle(&mut g);
    g.state.players[p.index()].mana = [8; 6];
    let ordinary = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, ordinary, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    let high = put(&mut g, p, "Serra Angel", Zone::Hand);
    cast(&mut g, high, None);
    let discard = Action::Discard {
        card: *g.state.players[p.index()].library.last().unwrap(),
    };
    reach(&mut g, &discard);
    act(&mut g, discard);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn littjara_sets_persistent_shapeshifter_base_stats_and_uses_every_qualifying_damage_source() {
    let p = Player::P0;
    let mut g = scenario(p);
    let other = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let target = put(
        &mut g,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    g.add_counter(target, CounterKind::Loyalty, 10);
    let s = enter(&mut g, p, "The Bears of Littjara");
    settle(&mut g);
    let token = creature_tokens(&g, p, 9297)[0].id;
    assert!(g.has_subtype(token, "God"));
    assert_eq!(stats(&g, token), (2, 2));
    chapter(&mut g, s);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    choose_target(&mut g, Target::Card(token));
    settle(&mut g);
    assert_eq!(stats(&g, token), (4, 4));
    chapter(&mut g, s);
    choose_target(&mut g, Target::Card(target));
    settle(&mut g);
    assert_eq!(g.counter_count(target, CounterKind::Loyalty), 2);
    g.finish_cleanup();
    assert_eq!(stats(&g, token), (4, 4));
}

#[test]
fn binding_destroys_an_opposing_nonland_searches_a_forest_and_grants_temporary_deathtouch() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let forest = put(&mut g, p, "Forest", Zone::Library);
    let s = enter(&mut g, p, "Binding the Old Gods");
    for id in [own, land] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    choose_target(&mut g, Target::Card(rival));
    settle(&mut g);
    assert_eq!(g.object_view(rival).zone, Zone::Graveyard);
    chapter(&mut g, s);
    let pick = Action::ChooseSearch { card: forest };
    reach(&mut g, &pick);
    act(&mut g, pick);
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.on_battlefield(forest) && g.object_view(forest).tapped);
    chapter(&mut g, s);
    settle(&mut g);
    assert!(g.keywords(own).contains(Keywords::DEATHTOUCH));
    g.finish_cleanup();
    assert!(!g.keywords(own).contains(Keywords::DEATHTOUCH));
}

#[test]
fn impostor_allows_friendly_or_opposing_counters_then_chooses_a_greatest_opposing_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let friend = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let weak = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let large = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let s = enter(&mut g, p, "Fall of the Impostor");
    choose_target(&mut g, Target::Card(weak));
    settle(&mut g);
    chapter(&mut g, s);
    choose_target(&mut g, Target::Card(friend));
    settle(&mut g);
    for id in [weak, friend] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    chapter(&mut g, s);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    choose_target(&mut g, Target::Player(p.other()));
    let pick = Action::SelectResolutionExile {
        object: g.object_ref(large),
    };
    reach(&mut g, &pick);
    let ineligible = Action::SelectResolutionExile {
        object: g.object_ref(weak),
    };
    reject(&mut g, ineligible);
    act(&mut g, pick);
    settle(&mut g);
    assert_eq!(g.object_view(large).zone, Zone::Exile);
    assert!(g.on_battlefield(weak));
}

#[test]
fn harald_mills_before_choosing_then_marks_elves_and_observes_each_friendly_attacker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let tyvar = put(&mut g, p, "Tyvar, Jubilant Brawler", Zone::Library);
    let s = enter(&mut g, p, "Harald Unites the Elves");
    passes(&mut g);
    let wanted = Action::SelectGraveyardReturn {
        object: g.object_ref(tyvar),
    };
    act(&mut g, wanted);
    settle(&mut g);
    assert!(g.on_battlefield(tyvar));
    chapter(&mut g, s);
    settle(&mut g);
    assert_eq!(g.counter_count(elf, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 0);
    chapter(&mut g, s);
    settle(&mut g);
    assert_eq!(g.object_view(s).zone, Zone::Graveyard);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: elf });
    act(&mut g, Action::FinishAttackers);
    let debuff = Action::ChooseTarget {
        target: Target::Card(enemy),
    };
    reach(&mut g, &debuff);
    choose_target(&mut g, Target::Card(enemy));
    settle(&mut g);
    assert_eq!(stats(&g, enemy), (2, 2));
}

#[test]
fn invasion_scries_then_reveals_the_drawn_giant_and_reduces_only_the_next_giant_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Hill Giant", Zone::Library);
    let s = enter(&mut g, p, "Invasion of the Giants");
    passes(&mut g);
    let cards = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(cards.len(), 2);
    for c in cards {
        act(
            &mut g,
            Action::ArrangeLibrary {
                card: c.id,
                destination: if c.id == giant {
                    LibraryDestination::Top
                } else {
                    LibraryDestination::Bottom
                },
            },
        );
    }
    settle(&mut g);
    chapter(&mut g, s);
    passes(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Hand);
    assert!(g.observe(p.other()).hand_choice.is_none());
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseHandCard { object: None });
    settle(&mut decline);
    assert_eq!(decline.state.players[p.other().index()].life, 20);
    let reveal = g.object_ref(giant);
    act(
        &mut g,
        Action::ChooseHandCard {
            object: Some(reveal),
        },
    );
    assert!(g.observe(p.other()).known_hand.contains(&reveal));
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    chapter(&mut g, s);
    settle(&mut g);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    cast(&mut g, giant, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 2);
}
