use super::*;

#[test]
fn a_temporary_nonlegendary_copy_uses_both_pest_boosts_and_keeps_its_own_counters() {
    let p = Player::P1;
    let mut g = scenario(p);
    let donor = spawn(&mut g, p, identity(8843), Zone::Battlefield);
    let recipient = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.add_counter(recipient, CounterKind::PlusOne, 1);
    let equation = spawn(&mut g, p, identity(8841), Zone::Hand);
    act(&mut g, Action::AnnounceBack { card: equation });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    branch_choice(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(donor).is_legendary());
    assert!(!g.object_view(recipient).is_legendary());
    assert!(g.object_view(recipient).has_subtype("Pest"));
    assert_eq!(stats(&g, donor), (4, 3));
    assert_eq!(stats(&g, recipient), (5, 4));
    assert_eq!(stats(&g, foreign), (2, 2));
    assert_eq!(g.object_view(equation).card, identity(8841));
    g.state.step = Step::Main2;
    let turn = g.state.turn;
    until(&mut g, |g| g.state.turn != turn);
    assert_eq!(stats(&g, recipient), (3, 3));
    assert_eq!(stats(&g, donor), (3, 2));
    let player = g.actor().unwrap();
    let murder = put(&mut g, player, "Murder", Zone::Hand);
    g.state.players[player.index()].mana = [8; 6];
    cast(&mut g, murder, Some(Target::Card(donor)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
}

#[test]
fn choosing_the_spell_face_keeps_search_results_private_and_charges_only_the_selected_cards() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Swamp", Zone::Library);
    let second = put(&mut g, p, "Bear Cub", Zone::Library);
    let third = put(&mut g, p, "Shock", Zone::Library);
    let search = spawn(&mut g, p, identity(8843), Zone::Hand);
    back(&mut g, search, &[]);
    pass_pair(&mut g);
    let other = g.observe(p.other());
    assert!(
        other
            .library_selection
            .is_none_or(|s| s.candidates.is_empty() && s.remaining.is_empty())
    );
    let mut empty = g.clone();
    act(&mut empty, Action::FinishLibrarySelection);
    settle(&mut empty);
    assert_eq!(empty.state.players[p.index()].life, 20);
    for card in [first, second, third] {
        assert_eq!(empty.object_view(card).zone, Zone::Graveyard);
    }
    act(&mut g, Action::SelectLibrary { card: second });
    branch_choice(&mut g, Action::SelectLibrary { card: first });
    act(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 14);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert_eq!(g.object_view(third).zone, Zone::Graveyard);
    assert_eq!(g.object_view(search).card, identity(8843));
    assert!(g.observe(p.other()).known_hand.is_empty());
}

#[test]
fn either_dean_can_read_previously_studied_cards_but_only_the_owner_can_retrieve_one() {
    let p = Player::P1;
    let mut g = scenario(p);
    let kianne = spawn(&mut g, p, identity(8851), Zone::Battlefield);
    let top = put(&mut g, p, "Hill Giant", Zone::Library);
    let mut land = g.clone();
    let forest = put(&mut land, p, "Forest", Zone::Library);
    act(&mut land, activation(kianne, 0));
    pay_activation(&mut land);
    settle(&mut land);
    assert_eq!(land.object_view(forest).zone, Zone::Hand);
    assert_eq!(land.counter_count(forest, CounterKind::Study), 0);
    act(&mut g, activation(kianne, 0));
    pay_activation(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    assert_eq!(g.counter_count(top, CounterKind::Study), 1);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Exile);
    let same_cost = put(&mut g, p, "Hill Giant", Zone::Exile);
    let other_cost = put(&mut g, p, "Bear Cub", Zone::Exile);
    let marked_land = put(&mut g, p, "Swamp", Zone::Exile);
    let unmarked = put(&mut g, p, "Shock", Zone::Exile);
    for id in [foreign, same_cost, other_cost, marked_land] {
        g.add_counter(id, CounterKind::Study, 1);
    }
    act(&mut g, activation(kianne, 1));
    pay(&mut g);
    settle(&mut g);
    let tokens = active_tokens(&g, p, identity(5347));
    assert_eq!(tokens.len(), 1);
    assert_eq!(g.counter_count(tokens[0], CounterKind::PlusOne), 2);
    let dean = spawn(&mut g, p, identity(8851), Zone::Hand);
    back(&mut g, dean, &[]);
    settle(&mut g);
    assert!(g.object_view(dean).keywords.contains(Keywords::FLYING));
    g.state.objects[dean as usize].summoning_sick = false;
    act(&mut g, activation(dean, 0));
    branch_choice(&mut g, Action::ChooseX { value: 0 });
    pay(&mut g);
    let before = g.state.players[p.index()].library.clone();
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    for id in [foreign, unmarked] {
        let invalid = choose_object(&g, id);
        reject(&mut g, invalid);
    }
    let take = choose_object(&g, top);
    branch_choice(&mut g, take);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.counter_count(top, CounterKind::Study), 0);
    assert_eq!(g.state.players[p.index()].library, before);
}

#[test]
fn a_countdown_survives_its_dean_while_the_other_dean_tracks_the_resulting_exile_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let uvilda = spawn(&mut g, p, identity(8867), Zone::Battlefield);
    let nassari = spawn(&mut g, p, identity(8867), Zone::Hand);
    back(&mut g, nassari, &[]);
    settle(&mut g);
    let own = put(&mut g, p, "Divination", Zone::Hand);
    let creature = put(&mut g, p, "Hill Giant", Zone::Hand);
    act(&mut g, activation(uvilda, 0));
    pay_activation(&mut g);
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::HandCardChoice { .. })
    });
    assert!(g.observe(p.other()).hand_choice.is_none());
    assert_eq!(
        g.observe(p).hand_choice.unwrap().candidates,
        vec![g.object_ref(own)]
    );
    let wrong = Some(g.object_ref(creature));
    reject(&mut g, Action::ChooseHandCard { object: wrong });
    let right = Some(g.object_ref(own));
    branch_choice(&mut g, Action::ChooseHandCard { object: right });
    settle(&mut g);
    assert_eq!(g.counter_count(own, CounterKind::Refine), 3);
    g.move_object(uvilda, Zone::Hand);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Library);
    let land = put(&mut g, p.other(), "Forest", Zone::Library);
    for (expected, counters) in [(land, 2), (foreign, 1)] {
        g.begin_step(Step::Upkeep);
        g.give_priority();
        until(&mut g, |g| {
            g.object_view(expected).zone == Zone::Exile
                && g.counter_count(own, CounterKind::Refine) == counters
                && g.state.stack.is_empty()
                && g.state.resolving.is_none()
                && g.state.pending == Pending::Priority
        });
        let grant = g
            .observe(p.other())
            .exile_permissions
            .into_iter()
            .find(|r| r.object == g.object_ref(expected))
            .unwrap();
        assert_eq!(grant.player, p);
        assert!(grant.cast_only && grant.spend_any_color && !grant.spend_any_mana);
    }
    g.state.step = Step::Main1;
    reject(&mut g, Action::PlayLand { card: land });
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceExile { card: foreign });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(foreign).controller, p);
    assert_eq!(g.counter_count(nassari, CounterKind::PlusOne), 1);
    g.pay_counters(own, &Counters::of(CounterKind::Refine, 1));
    g.give_priority();
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    let cast = Action::CastExiledDuringResolution {
        object: g.object_ref(own),
        face: CastFace::Normal,
    };
    reject(&mut g, cast.clone());
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    branch_choice(&mut g, cast);
    pay(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.counter_count(nassari, CounterKind::PlusOne), 2);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn both_torrent_faces_check_the_graveyard_card_or_discard_before_damage_and_round_odd_costs_up() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mur = put(&mut g, p, "Murder", Zone::Graveyard);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let source = spawn(&mut g, p, identity(8865), Zone::Hand);
    cast(&mut g, source, None);
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    reject(&mut g, Action::ChooseOptional { accept: false });
    let bad = choose_object(&g, bear);
    reject(&mut g, bad);
    let valid = choose_object(&g, mur);
    branch_choice(&mut g, valid);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    assert_eq!(g.object_view(mur).zone, Zone::Exile);
    let song = spawn(&mut g, p, identity(8865), Zone::Hand);
    let discard = put(&mut g, p, "Divination", Zone::Hand);
    let land = put(&mut g, p, "Swamp", Zone::Hand);
    let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    back(&mut g, song, &[]);
    pass_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::Discard { card: land });
    settle(&mut declined);
    assert_eq!(declined.object_view(target).damage, 0);
    branch_choice(&mut g, Action::Discard { card: discard });
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
}
