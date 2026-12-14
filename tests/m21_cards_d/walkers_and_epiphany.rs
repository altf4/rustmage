use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn next_turn(game: &mut Game, active: Player) {
    let turn = game.state.turn;
    game.state.step = Step::End;
    for _ in 0..6 {
        if game.state.turn != turn {
            assert_eq!(game.state.active, active);
            return;
        }
        act(game, Action::Pass);
    }
    panic!("turn did not advance");
}

fn cast_walker(game: &mut Game, player: Player, name: &str, starting_loyalty: u64) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    assert_eq!(
        game.counter_count(card, CounterKind::Loyalty),
        starting_loyalty
    );
    card
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn choose_target(target: Target) -> Action {
    Action::ChooseTarget { target }
}

fn finish_announcement(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(game, activation(card, ability));
    if let Some(target) = target {
        act(game, choose_target(target));
    }
    finish_announcement(game);
}

fn replay(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|row| row == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
}

#[test]
fn master_of_time_loots_at_opposing_priority_phases_an_exact_creature_and_takes_two_turns() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let teferi = cast_walker(&mut game, player, "Teferi, Master of Time", 3);

    let mut loot = game.clone();
    let drawn = put(&mut loot, player, "Island", Zone::Library);
    let discarded = put(&mut loot, player, "Plains", Zone::Hand);
    next_turn(&mut loot, opponent);
    act(&mut loot, Action::Pass);
    assert_eq!(loot.actor(), Some(player));
    activate(&mut loot, teferi, 0, None);
    assert_eq!(loot.counter_count(teferi, CounterKind::Loyalty), 4);
    pass_pair(&mut loot);
    assert_eq!(loot.object_view(drawn).zone, Zone::Hand);
    assert!(
        loot.observe(opponent)
            .objects
            .iter()
            .all(|o| o.id != drawn && o.id != discarded)
    );
    replay(&mut loot, Action::Discard { card: discarded });
    settle(&mut loot);
    assert_eq!(loot.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(loot.object_view(drawn).zone, Zone::Hand);
    if loot.actor() != Some(player) {
        act(&mut loot, Action::Pass);
    }
    reject(&mut loot, activation(teferi, 0));

    let mut phasing = game.clone();
    let ours = put(&mut phasing, player, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut phasing, opponent, "Hill Giant", Zone::Battlefield);
    let exact = phasing.object_ref(theirs);
    let gear = put(&mut phasing, player, "Short Bow", Zone::Battlefield);
    assert!(phasing.attach_equipment(phasing.object_ref(gear), exact));
    act(&mut phasing, activation(teferi, 1));
    reject(&mut phasing, choose_target(Target::Card(ours)));
    act(&mut phasing, choose_target(Target::Card(theirs)));
    finish_announcement(&mut phasing);
    settle(&mut phasing);
    assert_eq!(phasing.object_view(teferi).zone, Zone::Graveyard);
    assert_eq!(phasing.object_view(theirs).zone, Zone::PhasedOut);
    assert_eq!(phasing.object_view(gear).zone, Zone::PhasedOut);
    next_turn(&mut phasing, opponent);
    assert_eq!(phasing.object_view(theirs).zone, Zone::Battlefield);
    assert_eq!(phasing.object_ref(theirs), exact);
    assert_eq!(phasing.object_view(gear).attached_to, Some(exact));

    game.add_counter(teferi, CounterKind::Loyalty, 7);
    activate(&mut game, teferi, 2, None);
    settle(&mut game);
    assert_eq!(game.object_view(teferi).zone, Zone::Graveyard);
    for seat in [player, player, opponent] {
        next_turn(&mut game, seat);
    }
}

#[test]
fn timeless_voyager_draws_tucks_to_the_owner_and_holds_only_the_phased_cohort() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let teferi = cast_walker(&mut game, player, "Teferi, Timeless Voyager", 4);
    let own_top = put(&mut game, player, "Island", Zone::Library);
    let owned_by_us = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let forest = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.change_controller(game.object_ref(owned_by_us), opponent);

    let mut draw = game.clone();
    activate(&mut draw, teferi, 0, None);
    settle(&mut draw);
    assert_eq!(draw.object_view(own_top).zone, Zone::Hand);
    assert_eq!(draw.counter_count(teferi, CounterKind::Loyalty), 5);

    let mut tuck = game.clone();
    activate(&mut tuck, teferi, 1, Some(Target::Card(owned_by_us)));
    settle(&mut tuck);
    assert_eq!(tuck.counter_count(teferi, CounterKind::Loyalty), 1);
    assert_eq!(tuck.top_library_card(player), Some(owned_by_us));
    assert_eq!(tuck.object_view(owned_by_us).zone, Zone::Library);
    assert_ne!(tuck.top_library_card(opponent), Some(owned_by_us));

    game.add_counter(teferi, CounterKind::Loyalty, 4);
    let exact = game.object_ref(enemy);
    act(&mut game, activation(teferi, 2));
    reject(&mut game, choose_target(Target::Player(player)));
    act(&mut game, choose_target(Target::Player(opponent)));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(teferi).zone, Zone::Graveyard);
    for id in [owned_by_us, enemy] {
        assert_eq!(game.object_view(id).zone, Zone::PhasedOut);
    }
    for id in [own, forest] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    let later = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.phase_out_batch(&[later]);
    next_turn(&mut game, opponent);
    assert_eq!(game.object_view(later).zone, Zone::Battlefield);
    assert_eq!(game.object_view(enemy).zone, Zone::PhasedOut);
    next_turn(&mut game, player);
    assert_eq!(game.object_view(enemy).zone, Zone::PhasedOut);
    next_turn(&mut game, opponent);
    for id in [owned_by_us, enemy] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_ref(enemy), exact);
}

#[test]
fn ugin_uses_the_paid_loyalty_and_live_colors_then_keeps_the_ultimate_selection_private() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let ugin = cast_walker(&mut game, player, "Ugin, the Spirit Dragon", 7);
    let target = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let to_color = put(&mut game, opponent, "Gingerbrute", Zone::Battlefield);
    let to_clear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, opponent, "Island", Zone::Battlefield);

    let mut damage = game.clone();
    activate(&mut damage, ugin, 0, Some(Target::Card(target)));
    settle(&mut damage);
    assert_eq!(damage.counter_count(ugin, CounterKind::Loyalty), 9);
    assert_eq!(damage.object_view(target).zone, Zone::Graveyard);

    let mut sweep = game.clone();
    act(&mut sweep, activation(ugin, 1));
    reject(&mut sweep, Action::ChooseSourceCounterAmount { amount: 8 });
    replay(&mut sweep, Action::ChooseSourceCounterAmount { amount: 2 });
    finish_announcement(&mut sweep);
    sweep.set_color_effects(&[to_color], 2, AnimationDuration::EndOfTurn);
    sweep.set_color_effects(&[to_clear], 0, AnimationDuration::EndOfTurn);
    settle(&mut sweep);
    assert_eq!(sweep.counter_count(ugin, CounterKind::Loyalty), 5);
    for card in [own, to_color] {
        assert_eq!(sweep.object_view(card).zone, Zone::Exile);
    }
    for card in [ugin, target, land, to_clear] {
        assert_eq!(sweep.object_view(card).zone, Zone::Battlefield);
    }

    game.add_counter(ugin, CounterKind::Loyalty, 3);
    let body = put(&mut game, player, "Bear Cub", Zone::Library);
    let island = put(&mut game, player, "Island", Zone::Library);
    let spell = put(&mut game, player, "Shock", Zone::Library);
    let foreign = put(&mut game, opponent, "Forest", Zone::Hand);
    activate(&mut game, ugin, 2, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(ugin).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 7);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 7);
    let select = |g: &Game, card| Action::ChooseHandCard {
        object: Some(g.object_ref(card)),
    };
    for illegal in [foreign, spell] {
        let choice = select(&game, illegal);
        reject(&mut game, choice);
    }
    let chosen = select(&game, body);
    replay(&mut game, chosen);
    let hidden = game.observe(opponent);
    assert!(hidden.hand_choice.is_none());
    assert_eq!(
        hidden.hand_deployment.unwrap().selected_counts,
        [None, None]
    );
    assert!(
        hidden
            .objects
            .iter()
            .all(|o| o.id != body && o.id != island)
    );
    assert_eq!(game.object_view(body).zone, Zone::Hand);
    let chosen = select(&game, island);
    act(&mut game, chosen);
    act(&mut game, Action::ChooseHandCard { object: None });
    settle(&mut game);
    assert_eq!(game.object_view(body).zone, Zone::Battlefield);
    assert_eq!(game.object_view(island).zone, Zone::Battlefield);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
}

#[test]
fn wavecaster_flashes_and_only_reveals_the_exact_selected_voyager() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let library = put(&mut game, player, "Teferi, Timeless Voyager", Zone::Library);
    let graveyard = put(
        &mut game,
        player,
        "Teferi, Timeless Voyager",
        Zone::Graveyard,
    );
    let wrong = put(&mut game, player, "Teferi, Master of Time", Zone::Graveyard);
    let hidden = put(&mut game, player, "Shock", Zone::Library);
    let wavecaster = put(&mut game, player, "Teferi's Wavecaster", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, wavecaster, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(wavecaster).zone, Zone::Battlefield);
    assert_eq!(stats(&game, wavecaster), (3, 3));
    assert_eq!(game.state.active, opponent);
    let before_library = game.state.players[player.index()].library.clone();
    for (zones, chosen) in [
        ((false, false), None),
        ((false, true), Some(graveyard)),
        ((true, false), Some(library)),
    ] {
        let mut branch = game.clone();
        let (library_zone, graveyard_zone) = zones;
        act(
            &mut branch,
            Action::ChooseSearchZones {
                library: library_zone,
                graveyard: graveyard_zone,
            },
        );
        reject(&mut branch, Action::ChooseSearch { card: wrong });
        if library_zone {
            assert!(
                branch
                    .observe(opponent)
                    .zone_search
                    .unwrap()
                    .cards
                    .is_none()
            );
        }
        if let Some(card) = chosen {
            act(&mut branch, Action::ChooseSearch { card });
        }
        replay(&mut branch, Action::FinishSearch);
        settle(&mut branch);
        if let Some(card) = chosen {
            assert_eq!(branch.object_view(card).zone, Zone::Hand);
            assert!(
                branch
                    .observe(opponent)
                    .known_hand
                    .contains(&branch.object_ref(card))
            );
        }
        if !library_zone {
            assert_eq!(branch.state.players[player.index()].library, before_library);
        }
        assert!(
            branch
                .observe(opponent)
                .objects
                .iter()
                .all(|o| o.id != hidden)
        );
    }
}

#[test]
fn sublime_epiphany_resolves_all_five_modes_and_keeps_only_eligible_copy_lki() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let golem = put(&mut game, player, "Epitaph Golem", Zone::Battlefield);
    let grave_card = put(&mut game, player, "Forest", Zone::Graveyard);
    activate(&mut game, golem, 0, Some(Target::Card(grave_card)));
    let ability = game.state.stack.last().unwrap().id;
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    let original = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let exact = game.object_ref(original);
    game.apply_temporary_copy(
        exact,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    game.add_counter(original, CounterKind::PlusOne, 2);
    game.state.objects[original as usize].tapped = true;
    let own_land = put(&mut game, player, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let draw = put(&mut game, opponent, "Plains", Zone::Library);
    let epiphany = put(&mut game, player, "Sublime Epiphany", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: epiphany });
    act(&mut game, Action::ChooseMode { mode: 30 });
    act(&mut game, choose_target(Target::Spell(shock)));
    reject(&mut game, choose_target(Target::Spell(shock)));
    act(&mut game, choose_target(Target::Stack(ability)));
    reject(&mut game, choose_target(Target::Card(own_land)));
    act(&mut game, choose_target(Target::Card(original)));
    reject(&mut game, choose_target(Target::Card(enemy)));
    act(&mut game, choose_target(Target::Card(original)));
    act(&mut game, choose_target(Target::Player(opponent)));
    finish_announcement(&mut game);
    let token = game.state.objects.len() as CardId;
    let mut invalidated = game.clone();
    invalidated.move_object(original, Zone::Exile);
    invalidated.move_object(original, Zone::Battlefield);
    assert_ne!(invalidated.object_ref(original), exact);
    settle(&mut invalidated);
    assert_eq!(invalidated.state.objects.len(), token as usize);
    assert_eq!(invalidated.object_view(original).zone, Zone::Battlefield);
    assert_eq!(invalidated.object_view(draw).zone, Zone::Hand);
    assert_eq!(invalidated.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(invalidated.object_view(grave_card).zone, Zone::Graveyard);
    assert_eq!(
        invalidated.state.players[opponent.index()].life,
        STARTING_LIFE
    );

    act(&mut game, Action::Pass);
    replay(&mut game, Action::Pass);
    settle(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Hand);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(game.object_view(grave_card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE);
    let copy = game.object_view(token);
    assert!(copy.is_token());
    assert_eq!(copy.card, Card::HillGiant);
    assert_eq!((copy.power, copy.toughness), (3, 3));
    assert!(!copy.tapped);
    assert_eq!(copy.counters.get(CounterKind::PlusOne), 0);
}
