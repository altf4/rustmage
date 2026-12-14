use crate::cast_named;
use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, checkpoint, choose_targets, resolve,
    start_step, tokens,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pay_loyalty(game: &mut Game, walker: CardId, ability: u16, targets: &[Target]) {
    announce_activation(game, walker, ability);
    choose_targets(game, targets);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn has_emblem(game: &Game, player: Player, catalogue_id: u16) -> bool {
    let card = Card::from_catalogue_id(catalogue_id);
    game.observe(player.other())
        .objects
        .iter()
        .any(|o| o.zone == Zone::Command && o.card == card && o.controller == player)
}

fn finish_search(game: &mut Game, expected: CardId, decoy: CardId, library: bool, graveyard: bool) {
    let route = Action::ChooseSearchZones { library, graveyard };
    checkpoint(game, route.clone());
    apply_raw_and_index(game, route);
    reject(game, Action::ChooseSearch { card: decoy });
    act(game, Action::ChooseSearch { card: expected });
    act(game, Action::FinishSearch);
    resolve(game);
    assert_eq!(game.object_view(expected).zone, Zone::Hand);
}

#[test]
fn the_warsteed_finds_only_savage_herald_from_the_chosen_zone() {
    let player = Player::P0;
    let mut game = scenario(player);
    let grave = put(&mut game, player, "Garruk, Savage Herald", Zone::Graveyard);
    let library = put(&mut game, player, "Garruk, Savage Herald", Zone::Library);
    let other = put(&mut game, player, "Garruk, Unleashed", Zone::Graveyard);
    let mount = cast_named(&mut game, "Garruk's Warsteed", None);
    let mut library_branch = game.clone();
    finish_search(&mut library_branch, library, grave, true, false);
    assert_eq!(library_branch.object_view(grave).zone, Zone::Graveyard);
    finish_search(&mut game, grave, other, false, true);
    assert_eq!(game.object_view(library).zone, Zone::Library);
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&library)
    );
    assert!(game.keywords(mount).contains(Keywords::VIGILANCE));
}

#[test]
fn lilianas_scorn_can_search_after_an_indestructible_creature_survives() {
    let player = Player::P0;
    let mut game = scenario(player);
    let expected = put(&mut game, player, "Liliana, Death Mage", Zone::Graveyard);
    let other = put(&mut game, player, "Liliana of the Veil", Zone::Graveyard);
    let colossus = put(
        &mut game,
        player.other(),
        "Darksteel Colossus",
        Zone::Battlefield,
    );
    cast_named(&mut game, "Liliana's Scorn", Some(Target::Card(colossus)));
    let decline = Action::ChooseSearchZones {
        library: false,
        graveyard: false,
    };
    checkpoint(&mut game, decline.clone());
    let mut skipped = game.clone();
    let library = skipped.state.players[player.index()].library.clone();
    act(&mut skipped, decline);
    act(&mut skipped, Action::FinishSearch);
    resolve(&mut skipped);
    assert_eq!(skipped.object_view(expected).zone, Zone::Graveyard);
    assert_eq!(skipped.state.players[player.index()].library, library);

    finish_search(&mut game, expected, other, false, true);
    assert_eq!(game.object_view(colossus).zone, Zone::Battlefield);
}

#[test]
fn scrounger_offers_untargeted_loyalty_on_an_opponents_end_step_after_a_death() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let scrounger = put(&mut game, player, "Liliana's Scrounger", Zone::Battlefield);
    let own = put(&mut game, player, "Liliana of the Veil", Zone::Battlefield);
    let wrong = put(&mut game, player, "The Eternal Wanderer", Zone::Battlefield);
    let foreign = put(
        &mut game,
        opponent,
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    for walker in [own, wrong, foreign] {
        game.add_counter(walker, CounterKind::Loyalty, 4);
    }
    game.state.objects[own as usize].gained_keywords =
        Keywords::protection_from_color(ChoiceColor::Black);
    let victim = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let mut no_death = game.clone();
    start_step(&mut no_death, Step::End);
    assert!(no_death.state.stack.is_empty());

    cast_named(&mut game, "Shock", Some(Target::Card(victim)));
    resolve(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    start_step(&mut game, Step::End);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().object, game.object_ref(scrounger));
    assert!(trigger.targets.is_empty());
    let choice = Action::ChooseEffectObject {
        object: game.object_ref(own),
    };
    checkpoint(&mut game, choice.clone());
    assert_eq!(game.actor(), Some(player));
    for invalid in [wrong, foreign] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseEffectObject { object });
    }
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    resolve(&mut declined);
    assert_eq!(declined.counter_count(own, CounterKind::Loyalty), 4);
    apply_raw_and_index(&mut game, choice);
    resolve(&mut game);
    assert_eq!(game.counter_count(own, CounterKind::Loyalty), 5);
}

#[test]
fn garruk_unleashed_uses_the_post_token_count_and_creates_its_own_emblem() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = cast_named(&mut game, "Garruk, Unleashed", None);
    resolve(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let first = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let mut optional = game.clone();
    pay_loyalty(&mut optional, walker, 0, &[]);
    resolve(&mut optional);
    assert_eq!(optional.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(stats(&optional, first), (2, 2));

    let mut growth = game.clone();
    pay_loyalty(&mut growth, walker, 0, &[Target::Card(first)]);
    resolve(&mut growth);
    assert_eq!(stats(&growth, first), (5, 5));
    assert!(growth.keywords(first).contains(Keywords::TRAMPLE));

    let beast = Card::from_catalogue_id(5271);
    let mut equal = game.clone();
    pay_loyalty(&mut equal, walker, 1, &[]);
    resolve(&mut equal);
    assert_eq!(tokens(&equal, player, beast).len(), 1);
    assert_eq!(equal.counter_count(walker, CounterKind::Loyalty), 2);
    put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let mut behind = game.clone();
    pay_loyalty(&mut behind, walker, 1, &[]);
    resolve(&mut behind);
    assert_eq!(tokens(&behind, player, beast).len(), 1);
    assert_eq!(behind.counter_count(walker, CounterKind::Loyalty), 3);

    game.add_counter(walker, CounterKind::Loyalty, 3);
    pay_loyalty(&mut game, walker, 2, &[]);
    resolve(&mut game);
    assert!(has_emblem(&game, player, 9843));
}

#[test]
fn savage_herald_reveals_the_top_card_hits_another_creature_and_opens_damage_assignment() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = cast_named(&mut game, "Garruk, Savage Herald", None);
    resolve(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);

    let mut bottom = game.clone();
    let land = put(&mut bottom, player, "Island", Zone::Library);
    pay_loyalty(&mut bottom, walker, 0, &[]);
    act(&mut bottom, Action::Pass);
    act(&mut bottom, Action::Pass);
    if bottom
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut bottom, Action::FinishLibrarySelection);
    }
    resolve(&mut bottom);
    assert_eq!(
        bottom.state.players[player.index()].library.first(),
        Some(&land)
    );

    let mut revealed = game.clone();
    let creature = put(&mut revealed, player, "Bear Cub", Zone::Library);
    pay_loyalty(&mut revealed, walker, 0, &[]);
    let choice = Action::SelectLibrary { card: creature };
    checkpoint(&mut revealed, choice.clone());
    assert_eq!(
        revealed
            .observe(opponent)
            .library_selection
            .unwrap()
            .remaining[0]
            .id,
        creature
    );
    reject(&mut revealed, Action::FinishLibrarySelection);
    act(&mut revealed, choice);
    if revealed
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut revealed, Action::FinishLibrarySelection);
    }
    resolve(&mut revealed);
    assert_eq!(revealed.object_view(creature).zone, Zone::Hand);

    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let mut damage = game.clone();
    announce_activation(&mut damage, walker, 1);
    act(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    reject(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    choose_targets(&mut damage, &[Target::Card(blocker)]);
    if matches!(damage.state.pending, Pending::PayCosts { .. }) {
        pay(&mut damage);
    }
    resolve(&mut damage);
    assert_eq!(damage.object_view(blocker).damage, 2);
    assert_eq!(damage.object_view(attacker).damage, 0);

    game.add_counter(walker, CounterKind::Loyalty, 2);
    pay_loyalty(&mut game, walker, 2, &[]);
    resolve(&mut game);
    attack(&mut game, attacker);
    advance(&mut game, |g| g.state.pending == Pending::Blockers);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    let source = game.object_ref(attacker);
    let assign = Action::ChooseDamageAsUnblocked {
        source,
        accept: true,
    };
    checkpoint(&mut game, assign.clone());
    apply_raw_and_index(&mut game, assign);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.object_view(blocker).damage, 0);
}

#[test]
fn death_mage_recovers_an_own_creature_and_counts_only_the_target_players_creatures() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = cast_named(&mut game, "Liliana, Death Mage", None);
    resolve(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let recover = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let colossus = put(&mut game, opponent, "Darksteel Colossus", Zone::Battlefield);
    for (owner, name) in [
        (opponent, "Bear Cub"),
        (opponent, "Grizzly Bears"),
        (opponent, "Negate"),
        (player, "Hill Giant"),
    ] {
        put(&mut game, owner, name, Zone::Graveyard);
    }
    let mut plus = game.clone();
    pay_loyalty(&mut plus, walker, 0, &[Target::Card(recover)]);
    resolve(&mut plus);
    assert_eq!(plus.object_view(recover).zone, Zone::Hand);
    let mut minus = game.clone();
    pay_loyalty(&mut minus, walker, 1, &[Target::Card(colossus)]);
    resolve(&mut minus);
    assert_eq!(minus.object_view(colossus).zone, Zone::Battlefield);
    assert_eq!(
        minus.state.players[opponent.index()].life,
        STARTING_LIFE - 2
    );
    assert_eq!(minus.state.players[player.index()].life, STARTING_LIFE);

    game.add_counter(walker, CounterKind::Loyalty, 3);
    pay_loyalty(&mut game, walker, 2, &[Target::Player(opponent)]);
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 4);
}

#[test]
fn waker_of_the_dead_treats_an_empty_opposing_hand_differently_and_counts_all_own_cards() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = cast_named(&mut game, "Liliana, Waker of the Dead", None);
    resolve(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let own_card = put(&mut game, player, "Forest", Zone::Hand);
    let mut empty = game.clone();
    pay_loyalty(&mut empty, walker, 0, &[]);
    let own_discard = Action::Discard { card: own_card };
    checkpoint(&mut empty, own_discard.clone());
    act(&mut empty, own_discard.clone());
    resolve(&mut empty);
    assert_eq!(
        empty.state.players[opponent.index()].life,
        STARTING_LIFE - 3
    );
    assert_eq!(empty.object_view(own_card).zone, Zone::Graveyard);

    let mut both = game.clone();
    let other_card = put(&mut both, opponent, "Island", Zone::Hand);
    pay_loyalty(&mut both, walker, 0, &[]);
    checkpoint(&mut both, own_discard.clone());
    act(&mut both, own_discard);
    let enemy_discard = Action::Discard { card: other_card };
    checkpoint(&mut both, enemy_discard.clone());
    act(&mut both, enemy_discard);
    resolve(&mut both);
    assert_eq!(both.state.players[opponent.index()].life, STARTING_LIFE);
    assert_eq!(both.object_view(other_card).zone, Zone::Graveyard);

    put(&mut game, player, "Forest", Zone::Graveyard);
    put(&mut game, player, "Shock", Zone::Graveyard);
    put(&mut game, opponent, "Grizzly Bears", Zone::Graveyard);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let mut minus = game.clone();
    pay_loyalty(&mut minus, walker, 1, &[Target::Card(giant)]);
    resolve(&mut minus);
    assert_eq!(stats(&minus, giant), (1, 1));

    game.add_counter(walker, CounterKind::Loyalty, 3);
    pay_loyalty(&mut game, walker, 2, &[]);
    resolve(&mut game);
    assert!(has_emblem(&game, player, 9844));
}
