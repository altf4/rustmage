use super::*;

#[test]
fn jorn_untaps_the_current_snow_permanents_on_its_own_attack_even_if_it_leaves() {
    let p = Player::P0;
    let mut g = scenario(p);
    let jorn = put(
        &mut g,
        p,
        "Jorn, God of Winter // Kaldring, the Rimestaff",
        Zone::Battlefield,
    );
    let land = put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
    let snow = put(&mut g, p, "Icehide Troll", Zone::Battlefield);
    let ordinary = put(&mut g, p, "Forest", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Snow-Covered Island", Zone::Battlefield);
    assert!(g.object_view(jorn).snow && g.has_subtype(jorn, "God"));
    assert_eq!(stats(&g, jorn), (3, 3));
    for id in [land, ordinary, foreign, snow] {
        g.state.objects[id as usize].tapped = true;
    }
    g.begin_step(Step::Attackers);
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: jorn });
    act(&mut g, Action::FinishAttackers);
    assert!(g.object_view(jorn).tapped);
    let mut after = g.clone();
    settle(&mut after);
    for id in [land, snow, jorn] {
        assert!(!after.object_view(id).tapped);
    }
    assert!(after.object_view(ordinary).tapped && after.object_view(foreign).tapped);
    let destroy = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(jorn)));
    settle(&mut g);
    assert_eq!(g.object_view(jorn).zone, Zone::Graveyard);
    assert!(!g.object_view(land).tapped && !g.object_view(snow).tapped);
    assert!(g.object_view(foreign).tapped);
}

#[test]
fn aldergard_finds_a_snow_land_and_its_power_follows_other_snow_objects_only() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Snow-Covered Forest", Zone::Library);
    let nonsnow = put(&mut g, p, "Island", Zone::Library);
    let creature = put(&mut g, p, "Icehide Troll", Zone::Library);
    let enemy = put(&mut g, p.other(), "Icehide Troll", Zone::Battlefield);
    let spirit = enter(&mut g, p, "Spirit of the Aldergard");
    let pick = Action::ChooseSearch { card: land };
    reach(&mut g, &pick);
    assert!(g.object_view(spirit).snow);
    assert_eq!(stats(&g, spirit), (0, 4));
    for id in [creature, nonsnow] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishSearch);
    assert_eq!(decline.object_view(land).zone, Zone::Library);
    act(&mut g, pick);
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(
        g.observe(p.other()).zone_reveals[0].card,
        g.object_view(land).card
    );
    act(&mut g, Action::PlayLand { card: land });
    assert_eq!(stats(&g, spirit), (1, 4));
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let aura = put(&mut g, p, "Glittering Frost", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(forest)));
    settle(&mut g);
    assert!(g.object_view(forest).snow && g.object_view(aura).snow);
    assert_eq!(stats(&g, spirit), (3, 4));
    let control = g.object_ref(enemy);
    g.change_controller(control, p);
    assert_eq!(stats(&g, spirit), (4, 4));
    let disenchant = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, disenchant, Some(Target::Card(aura)));
    settle(&mut g);
    assert_eq!(stats(&g, spirit), (2, 4));
}

#[test]
fn maskwood_changes_controlled_creatures_and_owned_cards_then_makes_a_naturally_changeling_token() {
    let p = Player::P1;
    let mut g = scenario(p);
    let friend = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let grave = put(&mut g, p, "Goblin Piker", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Goblin Piker", Zone::Graveyard);
    let spell = put(&mut g, p, "Bear Cub", Zone::Hand);
    let top = put(&mut g, p, "Llanowar Elves", Zone::Library);
    let secret = put(&mut g, p, "Island", Zone::Hand);
    let nexus = enter(&mut g, p, "Maskwood Nexus");
    settle(&mut g);
    for id in [friend, spell, top, grave] {
        assert!(g.has_subtype(id, "Serpent") && g.has_subtype(id, "God"));
    }
    for id in [rival, foreign, secret, nexus] {
        assert!(!g.has_subtype(id, "Serpent"));
    }
    assert!(
        !g.observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == spell || o.id == top)
    );
    cast(&mut g, spell, None);
    assert!(g.has_subtype(spell, "God"));
    settle(&mut g);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activation(nexus, 0));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut g, activation(nexus, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(nexus).tapped);
    let token = creature_tokens(&g, p, 9297)[0].id;
    assert_eq!(stats(&g, token), (2, 2));
    g.state.players[p.index()].mana = [8; 6];
    let destroy = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(nexus)));
    settle(&mut g);
    assert!(!g.has_subtype(friend, "Serpent") && !g.has_subtype(grave, "God"));
    assert!(g.has_subtype(token, "Serpent") && g.has_subtype(token, "God"));
}

#[test]
fn waking_destroys_a_land_takes_a_land_from_either_graveyard_and_counts_the_target_now() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..3 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    put(&mut g, p.other(), "Island", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Swamp", Zone::Battlefield);
    let ours = put(&mut g, p, "Mountain", Zone::Graveyard);
    let beast = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let s = enter(&mut g, p, "Waking the Trolls");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(beast),
        },
    );
    choose_target(&mut g, Target::Card(land));
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    chapter(&mut g, s);
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(ours)
    }));
    choose_target(&mut g, Target::Card(land));
    settle(&mut g);
    assert!(g.on_battlefield(land));
    assert_eq!(g.object_view(land).owner, p.other());
    assert_eq!(g.object_view(land).controller, p);
    chapter(&mut g, s);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    choose_target(&mut g, Target::Player(p.other()));
    let mut equal = g.clone();
    for _ in 0..3 {
        put(&mut equal, p.other(), "Plains", Zone::Battlefield);
    }
    settle(&mut equal);
    assert!(creature_tokens(&equal, p, 9302).is_empty());
    settle(&mut g);
    let trolls = creature_tokens(&g, p, 9302);
    assert_eq!(trolls.len(), 3);
    for token in trolls {
        assert_eq!((token.power, token.toughness), (4, 4));
        assert!(token.keywords.contains(Keywords::TRAMPLE));
    }
}

#[test]
fn kardur_sacrifice_is_reflexive_each_player_discards_and_only_the_returned_card_gets_haste() {
    let p = Player::P0;
    let mut g = scenario(p);
    let victim = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let our_card = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    let their_card = put(&mut g, p.other(), "Llanowar Elves", Zone::Hand);
    let s = enter(&mut g, p, "Kardur's Vicious Return");
    passes(&mut g);
    let a = Action::Sacrifice {
        object: g.object_ref(victim),
    };
    let b = Action::Sacrifice {
        object: g.object_ref(rival),
    };
    reject(&mut g, b);
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert!(declined.on_battlefield(victim));
    assert_eq!(declined.state.players[p.other().index()].life, 20);
    act(&mut g, a);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    let damage = Action::ChooseTarget {
        target: Target::Player(p.other()),
    };
    reach(&mut g, &damage);
    choose_target(&mut g, Target::Player(p.other()));
    assert_eq!(g.state.players[p.other().index()].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    chapter(&mut g, s);
    for _ in 0..2 {
        if g.object_view(our_card).zone == Zone::Graveyard
            && g.object_view(their_card).zone == Zone::Graveyard
        {
            break;
        }
        let ours = Action::Discard { card: our_card };
        let theirs = Action::Discard { card: their_card };
        if g.legal_actions().contains(&theirs) {
            act(&mut g, theirs);
        } else {
            reach(&mut g, &ours);
            act(&mut g, ours);
        }
    }
    settle(&mut g);
    assert_eq!(g.object_view(our_card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(their_card).zone, Zone::Graveyard);
    chapter(&mut g, s);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(their_card),
        },
    );
    choose_target(&mut g, Target::Card(our_card));
    settle(&mut g);
    assert_eq!(g.object_view(our_card).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(our_card, CounterKind::PlusOne), 1);
    assert!(g.keywords(our_card).contains(Keywords::HASTE));
    assert!(!g.keywords(rival).contains(Keywords::HASTE));
    assert!(g.legal_actions().iter().any(
        |a| matches!(a,Action::ActivateMana{card,..}|Action::TapMana{card} if *card==our_card)
    ));
    for player in [p.other(), p] {
        g.begin_step(Step::End);
        g.give_priority();
        passes(&mut g);
        assert_eq!(g.state.active, player);
        assert_eq!(
            g.keywords(our_card).contains(Keywords::HASTE),
            player == p.other()
        );
    }
}
