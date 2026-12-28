use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_cast(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn cast_half(game: &mut Game, card: CardId, half: SplitHalf, targets: &[Target]) {
    act(game, split(card, half));
    for &value in targets {
        target(game, value);
    }
    finish_cast(game);
}

#[test]
fn appeal_uses_live_creature_count_and_authority_can_tap_two_or_choose_none() {
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Appeal // Authority", Zone::Hand);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let opposing = [
        put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield),
        put(&mut game, p.other(), "Hill Giant", Zone::Battlefield),
    ];
    assert_eq!(game.object_mana_value(card), 3);
    reject(&mut game, split(card, SplitHalf::Right));
    cast_half(&mut game, card, SplitHalf::Left, &[Target::Card(first)]);
    settle(&mut game);
    assert_eq!(stats(&game, first), (4, 4));
    assert!(game.keywords(first).contains(Keywords::TRAMPLE));

    let mut zero = game.clone();
    cast_half(&mut zero, card, SplitHalf::Right, &[]);
    settle(&mut zero);
    assert!(zero.keywords(first).contains(Keywords::VIGILANCE));
    assert!(!zero.object_view(opposing[0]).tapped);

    act(&mut game, split(card, SplitHalf::Right));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    target(&mut game, Target::Card(opposing[0]));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing[0]),
        },
    );
    target(&mut game, Target::Card(opposing[1]));
    finish_cast(&mut game);
    settle(&mut game);
    assert!(opposing.into_iter().all(|c| game.object_view(c).tapped));
    assert!(game.keywords(first).contains(Keywords::VIGILANCE));
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn consign_bounces_only_nonlands_and_oblivion_is_opposing_private_discard() {
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Consign // Oblivion", Zone::Hand);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let bearer = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Shock", Zone::Hand);
    let third = put(&mut game, p.other(), "Negate", Zone::Hand);
    assert_eq!(game.object_mana_value(card), 7);
    act(&mut game, split(card, SplitHalf::Left));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(bearer));
    finish_cast(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bearer).zone, Zone::Hand);

    act(&mut game, split(card, SplitHalf::Right));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    target(&mut game, Target::Player(p.other()));
    finish_cast(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(p.other()));
    assert!(!game.observe(p).objects.iter().any(|row| row.id == second));
    act(&mut game, Action::Discard { card: second });
    act(&mut game, Action::Discard { card: third });
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(third).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bearer).zone, Zone::Hand);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn grind_places_each_counter_and_dust_exiles_only_still_countered_creatures() {
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Grind // Dust", Zone::Hand);
    let first = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let untouched = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let veil = put(&mut game, p.other(), "Snakeskin Veil", Zone::Hand);
    cast_half(
        &mut game,
        card,
        SplitHalf::Left,
        &[Target::Card(first), Target::Card(second)],
    );
    settle(&mut game);
    for id in [first, second] {
        assert_eq!(game.counter_count(id, CounterKind::MinusOne), 1);
    }
    act(&mut game, split(card, SplitHalf::Right));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(untouched),
        },
    );
    target(&mut game, Target::Card(first));
    target(&mut game, Target::Card(second));
    finish_cast(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, veil, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(second, CounterKind::MinusOne), 0);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn leave_uses_ownership_and_chance_draws_the_actual_private_discard_count() {
    let p = Player::P1;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Leave // Chance", Zone::Hand);
    let owned = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(owned), p.other());
    game.change_controller(game.object_ref(opposing), p);
    let island = put(&mut game, p, "Island", Zone::Battlefield);
    act(&mut game, split(card, SplitHalf::Left));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    target(&mut game, Target::Card(owned));
    target(&mut game, Target::Card(island));
    finish_cast(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(owned).zone, Zone::Hand);
    assert_eq!(game.object_view(island).zone, Zone::Hand);

    cast_half(&mut game, card, SplitHalf::Right, &[]);
    pass_pair(&mut game);
    let mut skip = game.clone();
    act(&mut skip, Action::ChooseOptional { accept: false });
    assert_eq!(skip.state.players[p.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::Discard { card: owned });
    assert_eq!(game.object_view(owned).zone, Zone::Hand);
    if game
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: false })
    {
        act(&mut game, Action::ChooseOptional { accept: false });
    }
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(owned).zone, Zone::Graveyard);
    assert_eq!(game.object_view(island).zone, Zone::Hand);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn reason_orders_three_and_believe_privately_enters_the_exact_top_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Reason // Believe", Zone::Hand);
    let below = put(&mut game, p, "Shock", Zone::Library);
    let creature = put(&mut game, p, "Bear Cub", Zone::Library);
    let above = put(&mut game, p, "Island", Zone::Library);
    cast_half(&mut game, card, SplitHalf::Left, &[]);
    pass_pair(&mut game);
    for (card, destination) in [
        (creature, LibraryDestination::Top),
        (below, LibraryDestination::Bottom),
        (above, LibraryDestination::Bottom),
    ] {
        act(&mut game, Action::ArrangeLibrary { card, destination });
    }
    assert_eq!(game.top_library_card(p), Some(creature));
    cast_half(&mut game, card, SplitHalf::Right, &[]);
    pass_pair(&mut game);
    assert!(game.observe(p.other()).library_selection.is_none());
    let select = Action::SelectLibrary { card: creature };
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    assert_eq!(decline.object_view(creature).zone, Zone::Hand);
    assert_eq!(decline.state.players[p.index()].cards_drawn_this_turn, 0);
    act(&mut game, select);
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn refuse_reads_stack_x_and_cooperate_retargets_a_graveyard_cast_copy() {
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p.other(), "Refuse // Cooperate", Zone::Hand);
    let variable = put(&mut game, p, "Silver Scrutiny", Zone::Hand);
    let burn = put(&mut game, p, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: variable });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast_half(&mut game, card, SplitHalf::Left, &[Target::Spell(variable)]);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].life, 15);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 5);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);

    cast(&mut game, burn, Some(Target::Player(p.other())));
    act(&mut game, Action::Pass);
    cast_half(&mut game, card, SplitHalf::Right, &[Target::Spell(burn)]);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(p),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 13);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn struggle_counts_all_lands_and_survive_shuffles_both_graveyards() {
    let p = Player::P1;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Struggle // Survive", Zone::Hand);
    for land in ["Forest", "Mountain", "Island"] {
        put(&mut game, p, land, Zone::Battlefield);
    }
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let other = put(&mut game, p.other(), "Shock", Zone::Graveyard);
    cast_half(&mut game, card, SplitHalf::Left, &[Target::Card(victim)]);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let random = game.state.rng.0;
    cast_half(&mut game, card, SplitHalf::Right, &[]);
    settle(&mut game);
    for id in [own, other, victim] {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }
    assert_ne!(game.state.rng.0, random);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}
