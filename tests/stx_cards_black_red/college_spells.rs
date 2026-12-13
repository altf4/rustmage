use super::*;

#[test]
fn each_bounce_keeps_its_target_independent_and_the_wurm_can_return_to_a_short_library() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wurm = spawn(&mut g, p, identity(8817), Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let invalid = put(&mut g, p, "Murder", Zone::Graveyard);
    let helix = spawn(&mut g, p, identity(8871), Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: helix });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(invalid),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wurm),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(enemy, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(wurm).zone, Zone::Hand);
    assert_eq!(stale.object_view(enemy).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Hand);
    assert_eq!(g.object_view(wurm).zone, Zone::Hand);
    cast(&mut g, wurm, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert!(g.object_view(wurm).keywords.contains(Keywords::TRAMPLE));
    reject(&mut g, activation(wurm, 0));
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(wurm)));
    settle(&mut g);
    for remaining in [0, 1, 2, 4] {
        let mut branch = g.clone();
        let old_library = branch.state.players[p.index()].library.clone();
        for card in old_library.into_iter().skip(remaining) {
            branch.move_object(card, Zone::Exile);
        }
        act(&mut branch, activation(wurm, 0));
        pay(&mut branch);
        assert_eq!(branch.object_view(wurm).zone, Zone::Graveyard);
        settle(&mut branch);
        let library = &branch.state.players[p.index()].library;
        assert_eq!(library.iter().rev().nth(remaining.min(2)), Some(&wurm));
    }
}

#[test]
fn removing_the_opposing_target_at_end_step_still_grows_the_friendly_target() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, identity(8878), Zone::Hand);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let mana = [1, 0, 1, 0, 0, 1];
    g.state.players[p.index()].mana = mana;
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.active = p.other();
    g.begin_step(Step::End);
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.active = p;
    g.begin_step(Step::End);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    let mut one = g.clone();
    finish_targets(&mut one);
    pay(&mut one);
    settle(&mut one);
    assert_eq!(one.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(one.counter_count(friendly, CounterKind::PlusOne), 0);
    branch_choice(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, mana);
    g.move_object(enemy, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.counter_count(friendly, CounterKind::PlusOne), 1);
    assert_eq!(g.object_view(enemy).zone, Zone::Hand);
}

#[test]
fn x_spells_distinguish_library_size_from_exile_color_land_and_destruction_thresholds() {
    let p = Player::P0;
    let mut g = scenario(p);
    let top = ["Island", "Galvanic Iteration", "Negate", "Shock"]
        .map(|name| put(&mut g, p, name, Zone::Library));
    let studies = spawn(&mut g, p, identity(8882), Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: studies });
    act(&mut g, Action::ChooseX { value: 4 });
    pay(&mut g);
    settle(&mut g);
    assert!(
        top.iter()
            .all(|&card| g.object_view(card).zone == Zone::Exile)
    );
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    let treasure = active_tokens(&g, p, identity(5302));
    assert_eq!(treasure.len(), 1);
    let body = spawn(&mut g, p, identity(8877), Zone::Hand);
    let library = g.state.players[p.index()].library.len();
    cast(&mut g, body, None);
    settle(&mut g);
    let fractal = active_tokens(&g, p, identity(5347))[0];
    assert_eq!(stats(&g, fractal), (library as i128, library as i128));
    let rock = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let ground = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let blot = spawn(&mut g, p, identity(8876), Zone::Hand);
    for x in [0, 5, 6] {
        let mut branch = g.clone();
        branch.state.players[p.index()].mana = [8; 6];
        act(&mut branch, Action::AnnounceCast { card: blot });
        branch_choice(&mut branch, Action::ChooseX { value: x });
        pay(&mut branch);
        settle(&mut branch);
        let tokens = active_tokens(&branch, p, identity(8984));
        assert_eq!(tokens.len(), x as usize);
        for token in tokens {
            let view = branch.object_view(token);
            assert!(
                view.tapped
                    && view.keywords.contains(Keywords::FLYING)
                    && view.has_subtype("Inkling")
            );
            assert_eq!(view.colors, 5);
            assert_eq!(stats(&branch, token), (2, 1));
        }
        assert_eq!(branch.on_battlefield(rock), x < 6);
        assert_eq!(branch.on_battlefield(treasure[0]), x < 6);
        assert!(branch.on_battlefield(fractal) && branch.on_battlefield(ground));
    }
}

#[test]
fn an_instant_from_hand_can_pay_each_hybrid_pair_for_treasure_or_require_a_private_top_five_pick() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, identity(8880), Zone::Hand);
    let pick = put(&mut g, p, "Bear Cub", Zone::Library);
    let other = put(&mut g, p, "Island", Zone::Library);
    for blue in 0..=2 {
        let mut branch = g.clone();
        let pool = [0, blue, 0, 2 - blue, 0, 0];
        branch.state.players[p.index()].mana = pool;
        act(&mut branch, activation(spell, 0));
        if matches!(branch.state.pending, Pending::ActivationCost { .. }) {
            choose(&mut branch, |a| {
                matches!(a, Action::ChooseActivationCost { .. })
            });
        }
        act(&mut branch, Action::PayCosts { payment: pool });
        assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
        assert!(active_tokens(&branch, p, identity(5302)).is_empty());
        settle(&mut branch);
        assert_eq!(active_tokens(&branch, p, identity(5302)).len(), 1);
        reject(&mut branch, activation(spell, 0));
    }
    cast(&mut g, spell, Some(Target::Player(p.other())));
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 15);
    assert!(
        g.observe(p.other())
            .library_selection
            .is_none_or(|s| s.candidates.is_empty())
    );
    reject(&mut g, Action::FinishLibrarySelection);
    branch_choice(&mut g, Action::SelectLibrary { card: pick });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(pick).zone, Zone::Hand);
    assert!(
        g.state.players[p.index()]
            .library
            .iter()
            .take(4)
            .any(|&id| id == other)
    );
    assert!(g.observe(p.other()).known_hand.is_empty());
}

#[test]
fn a_sweep_counts_only_small_nonland_permanents_actually_destroyed_for_its_split_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let rock = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let bigger = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[protected as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let land = put(&mut g, p.other(), "Treasure Vault", Zone::Battlefield);
    let ritual = spawn(&mut g, p, identity(8881), Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 1, 2];
    cast(&mut g, ritual, None);
    pass_pair(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(rock).zone, Zone::Graveyard);
    for id in [bigger, protected, land] {
        assert!(g.on_battlefield(id));
    }
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 1, 1, 0, 0, 0],
        },
    );
    for black in 0..=2 {
        let mut branch = g.clone();
        let production = [0, 0, black, 0, 2 - black, 0];
        branch_choice(&mut branch, Action::ChooseMana { production });
        settle(&mut branch);
        assert_eq!(branch.state.players[p.index()].mana, production);
    }
}

#[test]
fn paying_ten_life_only_untaps_controlled_lands_and_each_players_upkeep_makes_a_pest() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = spawn(&mut g, p, identity(8872), Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let enemy_land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for card in [land, enemy_land, other] {
        g.state.objects[card as usize].tapped = true;
    }
    let mut poor = g.clone();
    poor.state.players[p.index()].life = 9;
    reject(&mut poor, activation(dragon, 0));
    act(&mut g, activation(dragon, 0));
    pay_activation(&mut g);
    assert_eq!(g.state.players[p.index()].life, 10);
    assert!(g.object_view(land).tapped);
    settle(&mut g);
    assert!(!g.object_view(land).tapped);
    assert!(g.object_view(enemy_land).tapped && g.object_view(other).tapped);
    reject(&mut g, activation(dragon, 0));
    for (n, active) in [p.other(), p].into_iter().enumerate() {
        g.state.active = active;
        g.begin_step(Step::Upkeep);
        g.give_priority();
        until(&mut g, |g| {
            active_tokens(g, p, identity(8985)).len() == n + 1
        });
        assert!(active_tokens(&g, p.other(), identity(8985)).is_empty());
    }
}

#[test]
fn the_controller_selects_the_upkeep_sacrifice_and_only_sacrificing_the_demon_prompts_discard() {
    let p = Player::P0;
    let mut g = scenario(p);
    let demon = spawn(&mut g, p, identity(8884), Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
    let enemy_bf = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.begin_step(Step::Upkeep);
    g.give_priority();
    let object = g.object_ref(demon);
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::Sacrifice { object })
    });
    let invalid = g.object_ref(enemy_bf);
    reject(&mut g, Action::Sacrifice { object: invalid });
    let mut fodder = g.clone();
    let offered = fodder.object_ref(other);
    act(&mut fodder, Action::Sacrifice { object: offered });
    settle(&mut fodder);
    assert_eq!(fodder.object_view(enemy).zone, Zone::Hand);
    assert_eq!(fodder.state.players[p.index()].life, 20);
    branch_choice(&mut g, Action::Sacrifice { object });
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::Discard { card: enemy })
    });
    assert_eq!(g.actor(), Some(p.other()));
    assert!(!g.observe(p).objects.iter().any(|v| v.id == enemy));
    act(&mut g, Action::Discard { card: enemy });
    settle(&mut g);
    assert_eq!(g.object_view(demon).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[p.index()].life, 22);
}
