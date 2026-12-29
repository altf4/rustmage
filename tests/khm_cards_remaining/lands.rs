use super::*;

fn sacrifice_ability(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 1,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn the_seven_sacrifice_lands_enter_tapped_and_use_their_own_printed_mana_color() {
    let p = Player::P0;
    for (name, color) in [
        ("Bretagard Stronghold", 4),
        ("Gates of Istfell", 0),
        ("Gnottvold Slumbermound", 3),
        ("Great Hall of Starnheim", 2),
        ("Immersturm Skullcairn", 2),
        ("Skemfar Elderhall", 4),
        ("Surtland Frostpyre", 3),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped);
        reject(&mut game, sacrifice_ability(land));
        game.state.objects[land as usize].tapped = false;
        game.state.players[p.index()].mana = [0; 6];
        land_mana_for(&mut game, land, color, false);
    }
}

#[test]
fn bretagard_pays_for_two_own_targets_and_retains_only_the_permanent_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Bretagard Stronghold", Zone::Battlefield);
    let a = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let q = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let mut wrong_time = game.clone();
    wrong_time.state.step = Step::End;
    reject(&mut wrong_time, sacrifice_ability(land));
    game.state.players[p.index()].mana = [2, 0, 0, 0, 1, 0];
    act(&mut game, sacrifice_ability(land));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(q),
        },
    );
    target(&mut game, Target::Card(a));
    target(&mut game, Target::Card(b));
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    settle(&mut game);
    let boost = Keywords::VIGILANCE.union(Keywords::LIFELINK);
    for card in [a, b] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
        assert!(game.object_view(card).keywords.contains(boost));
    }
    game.begin_step(Step::End);
    game.prepare_triggers();
    passes(&mut game);
    for card in [a, b] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
        assert!(!game.object_view(card).keywords.intersects(boost));
    }
}

#[test]
fn istfell_draws_both_cards_when_life_gain_is_prohibited() {
    let p = Player::P1;
    let mut root = scenario(p);
    let land = put(&mut root, p, "Gates of Istfell", Zone::Battlefield);
    root.state.step = Step::BeginCombat;
    root.state.players[p.index()].mana = [1, 2, 0, 0, 0, 2];
    for prohibited in [false, true] {
        let mut game = root.clone();
        game.state.players[p.index()].cannot_gain_life_until_cleanup = prohibited;
        act(&mut game, sacrifice_ability(land));
        pay(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        settle(&mut game);
        let state = &game.state.players[p.index()];
        assert_eq!(state.life, if prohibited { 20 } else { 22 });
        assert_eq!(state.cards_drawn_this_turn, 2);
    }
}

#[test]
fn slumbermound_creates_a_troll_only_if_its_target_stays_legal() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Gnottvold Slumbermound", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Plains", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 2, 3];
    act(&mut game, sacrifice_ability(land));
    target(&mut game, Target::Card(other));
    finish_targets(&mut game);
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(other, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.controlled_token_ids(p).count(), 0);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    let token = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, token), (4, 4));
    assert!(game.has_subtype(token, "Troll") && game.keywords(token).contains(Keywords::TRAMPLE));
}

#[test]
fn starnheim_sacrifices_the_land_and_a_controlled_creature_before_making_its_angel() {
    let p = Player::P1;
    let mut game = scenario(p);
    let hall = put(&mut game, p, "Great Hall of Starnheim", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.players[p.index()].mana = [2, 0, 1, 0, 0, 0];
    reject(&mut game, sacrifice_ability(hall));
    let friendly = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let friendly = game.object_ref(friendly);
    let foreign = game.object_ref(foreign);
    act(&mut game, sacrifice_ability(hall));
    for _ in 0..8 {
        match game.state.pending {
            Pending::PayCosts { .. } => pay(&mut game),
            Pending::CastCosts { .. } => {
                choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }))
            }
            Pending::AdditionalCost { .. } => {
                reject(&mut game, Action::ChooseAdditionalCost { object: foreign });
                act(&mut game, Action::ChooseAdditionalCost { object: friendly });
            }
            Pending::Priority => break,
            ref other => panic!("unexpected Starnheim cost state {other:?}"),
        }
    }
    assert_eq!(game.object_view(hall).zone, Zone::Graveyard);
    assert_eq!(game.object_view(friendly.card).zone, Zone::Graveyard);
    assert_eq!(game.controlled_token_ids(p).count(), 0);
    settle(&mut game);
    let token = game.controlled_token_ids(p).next().unwrap();
    assert!(game.has_subtype(token, "Angel"));
    assert!(
        game.keywords(token)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
}

#[test]
fn skullcairn_deals_damage_before_the_target_player_chooses_which_card_to_discard() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let land = put(&mut game, p, "Immersturm Skullcairn", Zone::Battlefield);
    let hidden = put(&mut game, q, "Grizzly Bears", Zone::Hand);
    let kept = put(&mut game, q, "Mountain", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 1, 2, 0, 1];
    act(&mut game, sacrifice_ability(land));
    target(&mut game, Target::Player(q));
    finish_targets(&mut game);
    pay(&mut game);
    passes(&mut game);
    assert_eq!(game.state.players[q.index()].life, 17);
    assert_eq!(game.actor(), Some(q));
    assert!(game.observe(p).objects.iter().all(|o| o.id != hidden));
    act(&mut game, Action::Discard { card: hidden });
    assert_eq!(game.object_view(hidden).zone, Zone::Graveyard);
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
}

#[test]
fn elderhall_creates_two_elves_with_no_target_or_a_legal_target() {
    let p = Player::P1;
    let mut root = scenario(p);
    let land = put(&mut root, p, "Skemfar Elderhall", Zone::Battlefield);
    let ally = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    root.state.players[p.index()].mana = [0, 0, 2, 0, 1, 2];
    for select in [false, true] {
        let mut game = root.clone();
        act(&mut game, sacrifice_ability(land));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ally),
            },
        );
        if select {
            target(&mut game, Target::Card(enemy));
        }
        finish_targets(&mut game);
        pay(&mut game);
        if select {
            let mut stale = game.clone();
            stale.move_object(enemy, Zone::Hand);
            settle(&mut stale);
            assert_eq!(stale.controlled_token_ids(p).count(), 0);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(enemy).zone,
            if select {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        let tokens: Vec<_> = game.controlled_token_ids(p).collect();
        assert_eq!(tokens.len(), 2);
        for token in tokens {
            assert!(game.has_subtype(token, "Elf") && game.has_subtype(token, "Warrior"));
            assert_eq!(stats(&game, token), (1, 1));
        }
    }
}

#[test]
fn frostpyres_scry_finishes_before_its_bilateral_creature_damage() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Surtland Frostpyre", Zone::Battlefield);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 2, 0, 1, 0, 2];
    act(&mut game, sacrifice_ability(land));
    pay(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    passes(&mut game);
    assert!(game.on_battlefield(own) && game.on_battlefield(enemy));
    let scry = game.observe(p).library_choice.unwrap();
    assert_eq!(scry.remaining.len(), 2);
    assert!(game.observe(p.other()).library_choice.is_none());
    for card in scry.remaining {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            },
        );
    }
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(giant).damage, 2);
}
