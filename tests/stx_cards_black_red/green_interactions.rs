use super::*;

#[test]
fn one_gain_with_a_replacement_places_one_counter_and_sets_the_available_single_color_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let troll = spawn(&mut g, p, identity(8828), Zone::Battlefield);
    let researcher = spawn(&mut g, p, identity(8875), Zone::Battlefield);
    let source = spawn(&mut g, p, identity(8813), Zone::Battlefield);
    let cervin = spawn(&mut g, p, identity(8838), Zone::Hand);
    cast(&mut g, cervin, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.counter_count(researcher, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, troll), (2, 3));
    assert!(g.object_view(troll).keywords.contains(Keywords::VIGILANCE));
    assert!(
        g.object_view(researcher)
            .keywords
            .contains(Keywords::MENACE)
    );
    let pump = spawn(&mut g, p, identity(8826), Zone::Hand);
    cast(&mut g, pump, Some(Target::Card(cervin)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 26);
    assert_eq!(g.counter_count(researcher, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, troll), (4, 4));
    assert_eq!(stats(&g, cervin), (9, 8));
    g.state.players[p.index()].mana = [0; 6];
    let wrong = [3, 3, 0, 0, 0, 0];
    assert!(!g.legal_actions().iter().any(|a|matches!(a,Action::ActivateMana{card,production,..}|Action::AnnounceMana{card,production,..} if *card==source && *production==wrong)));
    let want = [0, 0, 0, 6, 0, 0];
    let actions = g.legal_actions();
    let mana=actions.into_iter().find(|a|matches!(a,Action::ActivateMana{card,ability:1,production,..}|Action::AnnounceMana{card,ability:1,production,..} if *card==source && *production==want)).unwrap();
    branch_choice(&mut g, mana);
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut g);
    }
    assert_eq!(g.state.players[p.index()].mana, want);
}

#[test]
fn a_private_look_reveals_just_the_selected_creature_and_gains_life_when_nothing_is_taken() {
    let p = Player::P1;
    let mut g = scenario(p);
    let offered = spawn(&mut g, p, identity(8837), Zone::Library);
    let land = put(&mut g, p, "Mountain", Zone::Library);
    let spell = spawn(&mut g, p, identity(8814), Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: land });
    let mut declined = g.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    settle(&mut declined);
    assert_eq!(declined.object_view(offered).zone, Zone::Library);
    assert_eq!(declined.state.players[p.index()].life, 23);
    act(&mut g, Action::SelectLibrary { card: offered });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch_choice(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(offered).zone, Zone::Hand);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(offered))
    );
    assert_eq!(g.state.players[p.index()].life, 23);
    cast(&mut g, offered, None);
    settle(&mut g);
    assert_eq!(stats(&g, offered), (2, 4));
    assert!(g.object_view(offered).has_subtype("Crocodile"));
}

#[test]
fn signed_repeated_power_and_once_doubled_stats_use_the_current_creature_and_clean_up_independently()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    let elf = spawn(&mut g, p, identity(8835), Zone::Battlefield);
    let big = spawn(&mut g, p, identity(8816), Zone::Hand);
    cast(&mut g, big, Some(Target::Card(elf)));
    settle(&mut g);
    assert_eq!(stats(&g, elf), (5, 5));
    assert_eq!(g.counter_count(elf, CounterKind::PlusOne), 1);
    assert!(g.object_view(elf).keywords.contains(Keywords::REACH));
    let exponential = spawn(&mut g, p, identity(8824), Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 4];
    act(&mut g, Action::AnnounceCast { card: exponential });
    reject(&mut g, Action::ChooseX { value: 3 });
    branch_choice(&mut g, Action::ChooseX { value: 2 });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(elf),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, elf), (20, 5));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 4];
    act(&mut g, activation(elf, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, elf), (40, 10));
    g.state.step = Step::Main2;
    let turn = g.state.turn;
    until(&mut g, |g| g.state.turn != turn);
    assert_eq!(stats(&g, elf), (3, 3));
    assert!(!g.object_view(elf).keywords.contains(Keywords::REACH));
}

#[test]
fn fight_pricing_uses_a_previous_cast_and_delayed_life_uses_the_targets_later_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let fight = spawn(&mut g, p, identity(8831), Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut g, Action::AnnounceCast { card: fight });
    let cantrip = spawn(&mut g, p, identity(8818), Zone::Hand);
    cast(&mut g, cantrip, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert!(g.object_view(bear).keywords.contains(Keywords::TRAMPLE));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    announce(&mut g, fight, &[Target::Card(bear), Target::Card(giant)]);
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(stats(&g, bear), (3, 4));
    assert_eq!(g.object_view(bear).damage, 3);
    let giant = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    g.add_counter(giant, CounterKind::Shield, 1);
    let tendrils = spawn(&mut g, p, identity(8820), Zone::Hand);
    g.state.players[p.index()].mana = [8; 6];
    announce(&mut g, tendrils, &[Target::Card(bear), Target::Card(giant)]);
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 0);
    let life = g.state.players[p.index()].life;
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(giant)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 2);
}

#[test]
fn the_searched_fractal_land_counts_its_own_entry_and_changes_the_eighth_land_thresholds() {
    let p = Player::P1;
    let mut g = scenario(p);
    let reach = spawn(&mut g, p, identity(8836), Zone::Battlefield);
    let pugilist = spawn(&mut g, p, identity(8841), Zone::Battlefield);
    for _ in 0..6 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let seventh = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: seventh });
    let land = put(&mut g, p, "Island", Zone::Library);
    assert_eq!(stats(&g, reach), (2, 2));
    assert_eq!(stats(&g, pugilist), (3, 3));
    let spell = spawn(&mut g, p, identity(8823), Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseSearch { card: land });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    let view = g.object_view(land);
    assert!(view.tapped && view.has_subtype("Fractal") && view.kinds & 3 == 3);
    assert_eq!(stats(&g, land), (2, 2));
    assert_eq!(view.colors, 18);
    assert_eq!(stats(&g, reach), (4, 4));
    assert_eq!(stats(&g, pugilist), (8, 8));
    assert!(g.object_view(reach).keywords.contains(Keywords::REACH));
    assert!(g.object_view(pugilist).keywords.contains(Keywords::TRAMPLE));
    let old = g.object_ref(land);
    g.move_object(land, Zone::Hand);
    assert_ne!(g.object_ref(land), old);
    assert_eq!(stats(&g, reach), (2, 2));
    assert_eq!(stats(&g, pugilist), (3, 3));
}
