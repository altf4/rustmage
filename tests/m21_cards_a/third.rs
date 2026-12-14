use super::*;
use crate::support::*;

#[test]
fn a_flashing_priest_redirects_uncast_creatures_and_spares_cast_spells_and_tokens() {
    let active = Player::P0;
    let priest_owner = active.other();
    let mut game = scenario(active);
    let priest = candidate(&mut game, priest_owner, "Containment Priest", Zone::Hand);
    let body = put(&mut game, active, "Bear Cub", Zone::Hand);
    cast(&mut game, body, None);
    act(&mut game, Action::Pass);
    cast(&mut game, priest, None);
    settle(&mut game);
    assert_eq!(game.object_view(priest).zone, Zone::Battlefield);
    assert_eq!(game.object_view(body).zone, Zone::Battlefield);
    let reserve = put(&mut game, active, "Bear Cub", Zone::Graveyard);
    assert_eq!(
        game.move_object(reserve, Zone::Battlefield).destination,
        Zone::Exile
    );
    let from_own_yard = put(&mut game, priest_owner, "Bear Cub", Zone::Graveyard);
    assert_eq!(
        game.move_object(from_own_yard, Zone::Battlefield)
            .destination,
        Zone::Exile
    );

    let reinforcements = put(&mut game, active, "Resolute Reinforcements", Zone::Hand);
    let expected_token = game.state.objects.len() as CardId;
    cast(&mut game, reinforcements, None);
    settle(&mut game);
    assert_eq!(game.object_view(reinforcements).zone, Zone::Battlefield);
    let token = game.object_view(expected_token);
    assert_eq!(token.zone, Zone::Battlefield);
    assert!(token.is_token() && token.has_subtype("Soldier"));
}

#[test]
fn dub_and_demonic_embrace_add_type_and_stats_and_graveyard_embrace_costs_life_and_a_card() {
    fn clause(game: &mut Game, kind: CastCostClause) {
        let costs = game.observe(game.actor().unwrap()).cast_costs.unwrap();
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == kind)
            .unwrap() as u16;
        act(game, Action::ChooseCastCost { clause });
    }
    let player = Player::P0;
    let mut game = scenario(player);
    let body = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let dub = candidate(&mut game, player, "Dub", Zone::Hand);
    cast(&mut game, dub, Some(Target::Card(body)));
    settle(&mut game);
    let knight = game.object_view(body);
    assert_eq!(stats(&game, body), (4, 4));
    assert!(knight.has_subtype("Bear") && knight.has_subtype("Knight"));
    assert!(knight.keywords.contains(Keywords::FIRST_STRIKE));

    let grave_aura = candidate(&mut game, player, "Demonic Embrace", Zone::Graveyard);
    let route = Action::AnnounceGraveyardAdditionalCosts { card: grave_aura };
    reject(&mut game, route.clone());
    let discarded = put(&mut game, player, "Forest", Zone::Hand);
    let mut forbidden = game.clone();
    put(
        &mut forbidden,
        player.other(),
        "Yasharn, Implacable Earth",
        Zone::Battlefield,
    );
    reject(&mut forbidden, route.clone());
    act(&mut game, route);
    act(&mut game, target(body));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(&mut game, Action::BeginOrderedCosts);
    clause(&mut game, CastCostClause::Additional);
    let select = Action::ChooseAdditionalCost {
        object: game.object_ref(discarded),
    };
    act(&mut game, select);
    clause(&mut game, CastCostClause::Life(3));
    clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 3);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    settle(&mut game);
    let creature = game.object_view(body);
    assert_eq!(stats(&game, body), (7, 5));
    assert!(
        creature.has_subtype("Demon")
            && creature.has_subtype("Bear")
            && creature.has_subtype("Knight")
    );
    assert!(
        creature
            .keywords
            .contains(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    );
    game.move_object(dub, Zone::Graveyard);
    assert_eq!(stats(&game, body), (5, 3));
    assert!(!game.object_view(body).has_subtype("Knight"));
}

#[test]
fn capture_sphere_taps_at_flash_timing_and_only_the_present_aura_stops_the_untap() {
    let active = Player::P0;
    let other = active.other();
    let mut game = scenario(active);
    let bear = put(&mut game, active, "Bear Cub", Zone::Battlefield);
    let sphere = candidate(&mut game, other, "Capture Sphere", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, sphere, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.object_view(bear).tapped);
    assert_eq!(
        game.object_view(sphere).attached_to,
        Some(game.object_ref(bear))
    );
    let turn = game.state.turn;
    let mut removed = game.clone();
    removed.move_object(sphere, Zone::Graveyard);
    for (branch, still_tapped) in [(&mut game, true), (&mut removed, false)] {
        advance_to(branch, |g| {
            g.state.turn > turn && g.state.active == active && g.state.step == Step::Main1
        });
        assert_eq!(branch.object_view(bear).tapped, still_tapped);
    }
}

#[test]
fn enthralling_hold_restricts_only_cast_targeting_and_releases_control_when_removed() {
    let player = Player::P0;
    let mut game = scenario(player);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let aura = candidate(&mut game, player, "Enthralling Hold", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: aura });
    game.state.objects[victim as usize].tapped = true;
    cast(&mut game, aura, Some(Target::Card(victim)));
    game.state.objects[victim as usize].tapped = false;
    settle(&mut game);
    assert_eq!(game.object_view(victim).controller, player);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(victim))
    );
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(game.object_view(victim).controller, player.other());
}

#[test]
fn faiths_fetters_gains_life_disables_nonmana_actions_and_preserves_mana() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hound = candidate(&mut game, player, "Chandra's Magmutt", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let first = candidate(&mut game, player, "Faith's Fetters", Zone::Hand);
    let second = candidate(&mut game, player, "Faith's Fetters", Zone::Hand);
    cast(&mut game, first, Some(Target::Card(hound)));
    settle(&mut game);
    cast(&mut game, second, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 8);
    reject(&mut game, announce_activation(hound, 0));
    let before = game.state.players[player.index()].mana[4];
    act(&mut game, Action::TapMana { card: land });
    assert_eq!(game.state.players[player.index()].mana[4], before + 1);
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    reject(&mut game, Action::Attack { card: hound });
    game.move_object(first, Zone::Graveyard);
    act(&mut game, Action::Attack { card: hound });
}

#[test]
fn falconer_sends_a_tapped_bird_at_its_chosen_defender_and_tyrannodon_uses_live_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let falconer = candidate(&mut game, player, "Falconer Adept", Zone::Battlefield);
    let dinosaur = candidate(&mut game, player, "Drowsing Tyrannodon", Zone::Battlefield);
    let walker = put(
        &mut game,
        player.other(),
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let mut no_power = game.clone();
    advance_to(&mut no_power, |g| g.state.pending == Pending::Attackers);
    reject(&mut no_power, Action::Attack { card: dinosaur });
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(dinosaur)));
    settle(&mut game);
    assert!(game.keywords(dinosaur).contains(Keywords::DEFENDER));
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [falconer, dinosaur] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    let bird = game.state.objects.len() as CardId;
    pass_pair(&mut game);
    let defender = CombatDefender::Planeswalker(game.object_ref(walker));
    act(&mut game, Action::ChooseMobilizeDefender { defender });
    settle(&mut game);
    let token = game.object_view(bird);
    assert!(token.is_token() && token.has_subtype("Bird") && token.tapped && token.attacking);
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 1));
    assert!(token.keywords.contains(Keywords::FLYING));
    assert!(
        game.state
            .attackers
            .iter()
            .any(|entry| entry.card == bird && entry.defender == Some(defender))
    );
    assert!(!game.state.attacked_this_turn.contains(&token.reference));
}

#[test]
fn archfiends_vessel_only_creates_its_demon_for_a_successful_own_graveyard_exile() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vessel = candidate(&mut game, player, "Archfiend's Vessel", Zone::Graveyard);
    let count = game.state.objects.len();
    let own_move = game.entry_move(vessel, Zone::Battlefield, false);
    let mut foreign = game.clone();
    let mut stolen = own_move.clone();
    stolen.controller = player.other();
    foreign.stage_entries(vec![stolen], None);
    foreign.prepare_triggers();
    settle(&mut foreign);
    assert_eq!(foreign.object_view(vessel).zone, Zone::Battlefield);
    assert_eq!(foreign.state.objects.len(), count);

    game.stage_entries(vec![own_move], None);
    game.prepare_triggers();
    assert!(game.keywords(vessel).contains(Keywords::LIFELINK));
    let mut moved = game.clone();
    moved.move_object(vessel, Zone::Hand);
    settle(&mut moved);
    assert_eq!(moved.state.objects.len(), count);
    settle(&mut game);
    assert_eq!(game.object_view(vessel).zone, Zone::Exile);
    let demon = game.object_view(count as CardId);
    assert!(
        demon.is_token() && demon.has_subtype("Demon") && demon.keywords.contains(Keywords::FLYING)
    );
    assert_eq!((demon.power, demon.toughness, demon.colors), (5, 5, 4));
}

#[test]
fn bad_deal_draws_before_the_opponents_private_discard_and_each_player_loses_two() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Island", Zone::Hand);
    let drawn = ["Island", "Mountain"].map(|name| put(&mut game, player, name, Zone::Library));
    let discarded = put(&mut game, player.other(), "Plains", Zone::Hand);
    let spell = candidate(&mut game, player, "Bad Deal", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player.other()));
    for card in drawn {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    assert!(
        game.observe(player)
            .objects
            .iter()
            .all(|obj| obj.id != discarded)
    );
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE
    );
    reject(&mut game, Action::Discard { card: own });
    act(&mut game, Action::Discard { card: discarded });
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 2
    );
}

#[test]
fn cultivate_reveals_up_to_two_basics_and_only_the_chosen_one_enters_tapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let island = put(&mut game, player, "Island", Zone::Library);
    let land = put(&mut game, player, "Evolving Wilds", Zone::Library);
    let spell = candidate(&mut game, player, "Cultivate", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: land });
    let mut single = game.clone();
    act(&mut single, Action::ChooseSearch { card: forest });
    act(&mut single, Action::FinishSearch);
    settle(&mut single);
    assert_eq!(single.object_view(forest).zone, Zone::Battlefield);
    assert!(single.object_view(forest).tapped);
    assert_eq!(single.object_view(island).zone, Zone::Library);
    for card in [forest, island] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearchBattlefield { card: island });
    settle(&mut game);
    assert_eq!(game.object_view(island).zone, Zone::Battlefield);
    assert!(game.object_view(island).tapped);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(forest))
    );
}

#[test]
fn houndmaster_can_find_one_of_each_dog_and_counts_other_actual_attackers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let houndmaster = candidate(&mut game, player, "Alpine Houndmaster", Zone::Hand);
    let watchdog = candidate(&mut game, player, "Alpine Watchdog", Zone::Library);
    let duplicate = candidate(&mut game, player, "Alpine Watchdog", Zone::Library);
    let cur = candidate(&mut game, player, "Igneous Cur", Zone::Library);
    cast(&mut game, houndmaster, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(cur).zone, Zone::Library);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseSearch { card: watchdog });
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    act(&mut game, Action::ChooseSearch { card: cur });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    for card in [watchdog, cur] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(card))
        );
    }

    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.state.objects[houndmaster as usize].summoning_sick = false;
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [houndmaster, first, second] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    game.move_object(first, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(stats(&game, houndmaster), (3, 2));
}

#[test]
fn replicator_checks_the_same_name_pair_again_and_includes_its_own_name() {
    let player = Player::P0;
    let mut game = scenario(player);
    let replicate = candidate(&mut game, player, "Chrome Replicator", Zone::Hand);
    let same = candidate(&mut game, player, "Chrome Replicator", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    let mut no_pair = game.clone();
    no_pair.move_object(same, Zone::Exile);
    cast(&mut no_pair, replicate, None);
    settle(&mut no_pair);
    let count = no_pair.state.objects.len();
    cast(&mut game, replicate, None);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let mut removed = game.clone();
    removed.move_object(same, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.state.objects.len(), count);
    settle(&mut game);
    assert_eq!(game.state.objects.len(), count + 1);
    let token = game.object_view(count as CardId);
    assert!(token.is_token() && token.has_subtype("Construct") && token.kinds & 16 != 0);
    assert_eq!((token.power, token.toughness, token.colors), (4, 4, 0));
}

#[test]
fn aegis_and_firemaw_search_the_exact_named_planeswalker_in_the_chosen_zones() {
    let player = Player::P0;
    let mut game = scenario(player);
    let owned_target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opposing_target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let wrong = put(&mut game, player, "The Eternal Wanderer", Zone::Graveyard);
    let basri = candidate(&mut game, player, "Basri, Devoted Paladin", Zone::Graveyard);
    let chandra = candidate(
        &mut game,
        player,
        "Chandra, Flame's Catalyst",
        Zone::Library,
    );
    let spell = candidate(&mut game, player, "Basri's Aegis", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(owned_target));
    act(&mut game, target(opposing_target));
    finish_announcement(&mut game);
    pass_pair(&mut game);
    for card in [owned_target, opposing_target] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
    let library = game.state.players[player.index()].library.clone();
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: wrong });
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: basri });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(basri).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].library, library);

    let firemaw = candidate(&mut game, player, "Chandra's Firemaw", Zone::Hand);
    cast(&mut game, firemaw, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(
        &mut declined,
        Action::ChooseSearchZones {
            library: false,
            graveyard: false,
        },
    );
    act(&mut declined, Action::FinishSearch);
    settle(&mut declined);
    assert_eq!(declined.object_view(chandra).zone, Zone::Library);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: true,
            graveyard: false,
        },
    );
    assert!(
        game.observe(player.other())
            .zone_search
            .unwrap()
            .cards
            .is_none()
    );
    act(&mut game, Action::ChooseSearch { card: chandra });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(chandra).zone, Zone::Hand);
    assert!(game.keywords(firemaw).contains(Keywords::HASTE));
}
