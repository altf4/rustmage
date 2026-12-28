use super::*;

#[test]
fn ixalan_white_and_blue_reprints_keep_their_admitted_canonical_identities() {
    let canonical = [
        ("Air Elemental", 10655),
        ("Bishop's Soldier", 422),
        ("Cancel", 630),
        ("Castaway's Despair", 12311),
        ("Chart a Course", 729),
        ("Demystify", 14233),
        ("Depths of Desire", 14234),
        ("Dive Down", 1104),
        ("Encampment Keeper", 15094),
        ("Headwater Sentries", 12447),
        ("Huatli's Snubhorn", 12373),
        ("Kinjalli's Caller", 14649),
        ("Legion Conquistador", 12138),
        ("Legion's Judgment", 9624),
        ("Looming Altisaur", 13178),
        ("One With the Wind", 13662),
        ("Opt", 3027),
        ("Paladin of the Bloodstained", 14175),
        ("Pious Interdiction", 13667),
        ("Pirate's Prize", 14992),
        ("Prosperous Pirates", 14181),
        ("Pterodon Knight", 14704),
        ("Queen's Commission", 15538),
        ("Raptor Companion", 12145),
        ("Ritual of Rejuvenation", 13843),
        ("River's Rebuke", 3550),
        ("Run Aground", 14299),
        ("Sailor of Means", 12198),
        ("Settle the Wreckage", 3800),
        ("Shaper Apprentice", 14720),
        ("Shining Aerosaur", 12378),
        ("Shipwreck Looter", 16104),
        ("Shore Keeper", 14083),
        ("Siren Lookout", 15503),
        ("Skyblade of the Legion", 12379),
        ("Slash of Talons", 12349),
        ("Spell Pierce", 4005),
        ("Storm Fleet Spy", 4168),
        ("Storm Sculptor", 15509),
        ("Sunrise Seeker", 13031),
        ("Territorial Hammerskull", 14956),
        ("Vampire's Zeal", 16353),
        ("Watertrap Weaver", 12416),
        ("Wind Strider", 12387),
    ];
    for (name, id) in canonical {
        let card = Card::from_name(name).unwrap();
        assert_eq!(card, Card::from_catalogue_id(id), "{name}");
        assert!(card.is_supported(), "{name}");
    }
}

#[test]
fn canonical_sailor_creates_treasure_when_cast_and_again_after_ruse() {
    let mut game = scenario(P);
    let sailor = hand(&mut game, "Sailor of Means");
    let ruse = hand(&mut game, "Siren's Ruse");
    let treasure = Card::from_catalogue_id(5302);
    cast(&mut game, sailor, None);
    settle(&mut game);
    assert_eq!(count_card(&game, P, treasure), 1);
    let exact = game.object_ref(sailor);
    cast(&mut game, ruse, Some(Target::Card(sailor)));
    settle(&mut game);
    assert_ne!(game.object_ref(sailor), exact);
    assert_eq!(game.object_view(sailor).zone, Zone::Battlefield);
    assert_eq!(count_card(&game, P, treasure), 2);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn canonical_pterodon_knight_follows_the_current_dinosaur_and_receives_favorable_winds() {
    let mut game = scenario(P);
    let knight = battlefield(&mut game, "Pterodon Knight");
    battlefield(&mut game, "Favorable Winds");
    assert_eq!(stats(&game, knight), (3, 3));
    assert!(!game.object_view(knight).keywords.contains(Keywords::FLYING));
    let dino = battlefield(&mut game, "Looming Altisaur");
    assert_eq!(stats(&game, dino), (1, 7));
    assert_eq!(stats(&game, knight), (4, 4));
    assert!(game.object_view(knight).keywords.contains(Keywords::FLYING));
    game.move_object(dino, Zone::Graveyard);
    assert_eq!(stats(&game, knight), (3, 3));
}

#[test]
fn canonical_chart_and_fleet_spy_each_use_the_real_raid_declaration() {
    let mut game = scenario(P);
    let pirate = hand(&mut game, "Storm Fleet Spy");
    let chart = hand(&mut game, "Chart a Course");
    let attacker = battlefield(&mut game, "Grizzly Bears");
    let payment = hand(&mut game, "Forest");

    let mut without_raid = game.clone();
    cast(&mut without_raid, pirate, None);
    settle(&mut without_raid);
    assert_eq!(
        without_raid.state.players[P.index()].cards_drawn_this_turn,
        0
    );
    cast(&mut without_raid, chart, None);
    pass_pair(&mut without_raid);
    act(&mut without_raid, Action::Discard { card: payment });
    assert_eq!(without_raid.object_view(payment).zone, Zone::Graveyard);
    assert_eq!(
        without_raid.state.players[P.index()].cards_drawn_this_turn,
        2
    );

    declare(&mut game, &[attacker]);
    start_step(&mut game, Step::Main2);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, pirate, None);
    settle(&mut game);
    cast(&mut game, chart, None);
    settle(&mut game);
    assert_eq!(game.object_view(payment).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
}

#[test]
fn canonical_settle_targets_the_player_and_exiles_hexproof_attackers_before_basic_search() {
    let mut game = scenario(P);
    let attacker = battlefield(&mut game, "Grizzly Bears");
    let companion = battlefield(&mut game, "Huatli's Snubhorn");
    let bystander = battlefield(&mut game, "Raptor Companion");
    let miss = put(&mut game, P, "Short Sword", Zone::Library);
    let basic = put(&mut game, P, "Island", Zone::Library);
    let spell = put(&mut game, O, "Settle the Wreckage", Zone::Hand);
    game.state.objects[attacker as usize].gained_keywords = Keywords::HEXPROOF;
    declare(&mut game, &[attacker, companion]);
    assert!(!game.object_view(companion).tapped);
    act(&mut game, Action::Pass);
    game.state.players[O.index()].mana = [8; 6];
    cast(&mut game, spell, Some(Target::Player(P)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(attacker).zone, Zone::Exile);
    assert_eq!(game.object_view(companion).zone, Zone::Exile);
    assert_eq!(game.object_view(bystander).zone, Zone::Battlefield);
    assert_eq!(game.actor(), Some(P));
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: miss });
    act(&mut game, Action::ChooseSearch { card: basic });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
    assert!(game.object_view(basic).tapped);
}
