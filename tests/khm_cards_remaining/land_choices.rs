use super::*;

fn ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn select(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn karfell_pays_and_sacrifices_before_milling_then_returns_a_newly_milled_creature_tapped() {
    let p = Player::P1;
    let mut game = scenario(p);
    let port = put(&mut game, p, "Port of Karfell", Zone::Hand);
    act(&mut game, Action::PlayLand { card: port });
    assert!(game.object_view(port).tapped);
    reject(&mut game, ability(port, 1));

    game.state.objects[port as usize].tapped = false;
    let mut mana_branch = game.clone();
    mana_branch.state.players[p.index()].mana = [0; 6];
    land_mana_for(&mut mana_branch, port, 1, false);

    let creature = put(&mut game, p, "Hill Giant", Zone::Library);
    let foreign = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    game.state.step = Step::BeginCombat;
    game.state.players[p.index()].mana = [0, 1, 2, 0, 0, 2];
    reject(&mut game, ability(port, 1));
    game.state.players[p.index()].mana[5] += 1;
    act(&mut game, ability(port, 1));
    pay(&mut game);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    assert_eq!(game.object_view(port).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Library);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[p.index()].library.len(), 5);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    reject(&mut game, Action::DeclineEffectPayment);
    let object = game.object_ref(foreign);
    reject(&mut game, Action::SelectGraveyardReturn { object });
    let object = game.object_ref(creature);
    act(&mut game, Action::SelectGraveyardReturn { object });
    settle(&mut game);
    assert!(game.on_battlefield(creature) && game.object_view(creature).tapped);
    assert_ne!(game.object_ref(creature), object);
}

#[test]
fn faceless_haven_requires_snow_mana_and_reverts_at_cleanup() {
    let p = Player::P1;
    let mut game = scenario(p);
    let haven = put(&mut game, p, "Faceless Haven", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 3, 0];
    reject(&mut game, ability(haven, 1));
    game.state.players[p.index()].mana = [0; 6];
    land_mana_for(&mut game, haven, 5, true);
    reject(&mut game, ability(haven, 1));
    for name in ["Snow-Covered Island", "Snow-Covered Plains"] {
        let land = put(&mut game, p, name, Zone::Battlefield);
        act(&mut game, Action::TapMana { card: land });
    }
    act(&mut game, ability(haven, 1));
    pay(&mut game);
    assert!(!game.has_subtype(haven, "Giant"));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&game, haven), (4, 3));
    for subtype in ["Giant", "God", "Shapeshifter"] {
        assert!(game.has_subtype(haven, subtype));
    }
    let view = game.object_view(haven);
    assert!(view.card.is_land() && view.snow && view.tapped);
    assert!(view.keywords.contains(Keywords::VIGILANCE));
    assert!(!view.keywords.contains(Keywords::CHANGELING));
    game.begin_step(Step::End);
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(!game.has_subtype(haven, "Giant"));
    assert!(
        !game
            .object_view(haven)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
}

#[test]
fn mirrorlake_copies_only_a_surviving_own_creature_with_one_new_entry_counter() {
    let p = Player::P0;
    let mut game = scenario(p);
    let lake = put(&mut game, p, "Littjara Mirrorlake", Zone::Battlefield);
    let model = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(model, CounterKind::PlusOne, 4);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 2, 2];
    let mut combat = game.clone();
    combat.state.step = Step::BeginCombat;
    reject(&mut combat, ability(lake, 1));
    act(&mut game, ability(lake, 1));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    select(&mut game, model);
    pay(&mut game);
    assert_eq!(game.object_view(lake).zone, Zone::Graveyard);
    let mut stale = game.clone();
    stale.move_object(model, Zone::Hand);
    stale.move_object(model, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.controlled_token_ids(p).count(), 0);
    settle(&mut game);
    let token = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(game.object_view(token).card, game.object_view(model).card);
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, token), (3, 3));
    assert_eq!(stats(&game, model), (6, 6));
}

#[test]
fn vale_branches_on_its_entry_color_and_produces_snow_mana_in_only_that_color() {
    let p = Player::P0;
    let mut root = scenario(p);
    let vale = put(&mut root, p, "Shimmerdrift Vale", Zone::Hand);
    root.state.players[p.index()].mana = [0; 6];
    act(&mut root, Action::PlayLand { card: vale });
    let snapshot = root.snapshot();
    for (color, index) in [(ChoiceColor::White, 0), (ChoiceColor::Black, 2)] {
        let action = Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(color),
        };
        let mut game = root.clone();
        let mut indexed = root.clone();
        let action_index = root
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        indexed
            .apply_index(p, indexed.revision(), action_index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.object_view(vale).tapped && game.object_view(vale).snow);
        game.state.objects[vale as usize].tapped = false;
        let choices = game
            .legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ActivateMana { card, .. } if *card == vale))
            .count();
        assert_eq!(choices, 1);
        land_mana_for(&mut game, vale, index, true);
    }
    assert_eq!(root.snapshot(), snapshot);
}

#[test]
fn tyrite_adds_god_to_an_opposing_legend_and_preserves_it_with_an_indestructible_counter() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let sanctum = put(&mut game, p, "Tyrite Sanctum", Zone::Battlefield);
    let ordinary = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let legend = put(&mut game, q, "Fynn, the Fangbearer", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, ability(sanctum, 1));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ordinary),
        },
    );
    select(&mut game, legend);
    pay(&mut game);
    settle(&mut game);
    assert!(game.has_subtype(legend, "God") && game.has_subtype(legend, "Human"));
    assert_eq!(game.counter_count(legend, CounterKind::PlusOne), 1);

    game.state.objects[sanctum as usize].tapped = false;
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut game, ability(sanctum, 2));
    select(&mut game, legend);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(sanctum).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(legend, CounterKind::Indestructible), 1);
    assert!(
        game.object_view(legend)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    game.move_object(legend, Zone::Hand);
    game.move_object(legend, Zone::Battlefield);
    assert!(!game.has_subtype(legend, "God"));
    assert_eq!(game.counter_count(legend, CounterKind::Indestructible), 0);
}

#[test]
fn world_tree_grants_mana_at_six_lands_and_searches_for_gods_without_tapping_them() {
    let p = Player::P1;
    let mut game = scenario(p);
    let tree = put(&mut game, p, "The World Tree", Zone::Battlefield);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut game, p, "Island", Zone::Battlefield);
    }
    let grant = Action::TapGrantedMana {
        card: forest,
        grantor: game.object_ref(tree),
        production: [0, 0, 1, 0, 0, 0],
    };
    reject(&mut game, grant.clone());
    let sixth = put(&mut game, p, "Mountain", Zone::Hand);
    act(&mut game, Action::PlayLand { card: sixth });
    assert!(game.legal_actions().contains(&grant));

    let god = put(&mut game, p, "Ketramose, the New Dawn", Zone::Library);
    let shifter = put(&mut game, p, "Mistwalker", Zone::Library);
    let ordinary = put(&mut game, p, "Bear Cub", Zone::Library);
    game.state.players[p.index()].mana = [2, 2, 2, 2, 2, 0];
    act(&mut game, ability(tree, 1));
    pay(&mut game);
    assert!(!game.legal_actions().contains(&grant));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(p.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: ordinary });
    for card in [god, shifter] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    for card in [god, shifter] {
        assert!(game.on_battlefield(card) && !game.object_view(card).tapped);
    }
    assert_eq!(game.object_view(tree).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ordinary).zone, Zone::Library);
}
