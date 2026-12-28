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

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::ActivationCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
    for &value in targets {
        target(game, value);
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn god_pharaoh_plays_all_four_distinct_loyalty_abilities() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bolas = put(&mut game, p, "Nicol Bolas, God-Pharaoh", Zone::Hand);
    let struck = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let allied = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let hidden = put(&mut game, p.other(), "Mountain", Zone::Library);
    let borrowed = put(&mut game, p.other(), "Grizzly Bears", Zone::Library);
    let prefix = put(&mut game, p.other(), "Island", Zone::Library);
    let cards =
        ["Forest", "Shock", "Island"].map(|name| put(&mut game, p.other(), name, Zone::Hand));
    cast(&mut game, bolas, None);
    settle(&mut game);
    assert_eq!(game.counter_count(bolas, CounterKind::Loyalty), 7);

    let mut top = game.clone();
    activate(&mut top, bolas, 0, &[Target::Player(p.other())]);
    settle(&mut top);
    assert_eq!(top.object_view(prefix).zone, Zone::Exile);
    assert_eq!(top.object_view(hidden).zone, Zone::Library);
    assert_eq!(top.object_view(borrowed).zone, Zone::Exile);
    assert_eq!(top.counter_count(bolas, CounterKind::Loyalty), 9);
    act(
        &mut top,
        Action::AnnounceExileFree {
            card: borrowed,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut top);
    settle(&mut top);
    assert_eq!(top.object_view(borrowed).controller, p);
    assert_eq!(top.object_view(borrowed).zone, Zone::Battlefield);

    let mut exile = game.clone();
    activate(&mut exile, bolas, 1, &[]);
    pass_pair(&mut exile);
    let first = exile.object_ref(cards[0]);
    let second = exile.object_ref(cards[1]);
    act(
        &mut exile,
        Action::ChooseHandCard {
            object: Some(first),
        },
    );
    assert_eq!(exile.object_view(cards[0]).zone, Zone::Hand);
    assert!(exile.observe(p).hand_choice.is_none());
    act(
        &mut exile,
        Action::ChooseHandCard {
            object: Some(second),
        },
    );
    assert_eq!(exile.object_view(cards[0]).zone, Zone::Exile);
    assert_eq!(exile.object_view(cards[1]).zone, Zone::Exile);
    assert_eq!(exile.object_view(cards[2]).zone, Zone::Hand);
    assert_eq!(exile.counter_count(bolas, CounterKind::Loyalty), 8);

    let mut damage = game.clone();
    act(
        &mut damage,
        Action::AnnounceActivate {
            card: bolas,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Card(allied),
        },
    );
    reject(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    target(&mut damage, Target::Card(struck));
    if matches!(damage.state.pending, Pending::PayCosts { .. }) {
        pay(&mut damage);
    }
    settle(&mut damage);
    assert_eq!(damage.object_view(struck).zone, Zone::Graveyard);
    assert_eq!(damage.counter_count(bolas, CounterKind::Loyalty), 3);

    game.add_counter(bolas, CounterKind::Loyalty, 6);
    activate(&mut game, bolas, 3, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(struck).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(allied).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(bolas, CounterKind::Loyalty), 1);
}

#[test]
fn deceiver_uses_opponents_choice_destroy_and_seven_card_ultimate() {
    let p = Player::P1;
    let mut game = scenario(p);
    let bolas = put(&mut game, p, "Nicol Bolas, the Deceiver", Zone::Hand);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let card = put(&mut game, p.other(), "Island", Zone::Hand);
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, bolas, None);
    settle(&mut game);
    let mut plus = game.clone();
    activate(&mut plus, bolas, 0, &[]);
    pass_pair(&mut plus);
    assert_eq!(plus.actor(), Some(p.other()));
    assert_eq!(plus.counter_count(bolas, CounterKind::Loyalty), 8);
    let land = plus.object_ref(land);
    let permanent = plus.object_ref(victim);
    reject(&mut plus, Action::Sacrifice { object: land });
    let mut sacrifices = plus.clone();
    act(&mut sacrifices, Action::Sacrifice { object: permanent });
    assert_eq!(sacrifices.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(sacrifices.state.players[p.other().index()].life, 20);
    let mut discards = plus.clone();
    act(&mut discards, Action::Discard { card });
    assert_eq!(discards.object_view(card).zone, Zone::Graveyard);
    assert_eq!(discards.state.players[p.other().index()].life, 20);
    act(&mut plus, Action::DeclineEffectPayment);
    assert_eq!(plus.state.players[p.other().index()].life, 17);
    assert_eq!(plus.object_view(victim).zone, Zone::Battlefield);

    let mut minus = game.clone();
    activate(&mut minus, bolas, 1, &[Target::Card(victim)]);
    settle(&mut minus);
    assert_eq!(minus.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(minus.state.players[p.index()].cards_drawn_this_turn, 1);

    game.add_counter(bolas, CounterKind::Loyalty, 7);
    activate(&mut game, bolas, 2, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 7);
    assert_eq!(game.state.players[p.other().index()].life, 13);
}

#[test]
fn locust_god_loots_makes_hasty_fliers_and_returns_the_exact_dead_card() {
    let p = Player::P0;
    let mut game = scenario(p);
    let god = put(&mut game, p, "The Locust God", Zone::Hand);
    let dismissal = put(&mut game, p, "Murder", Zone::Hand);
    let drawn = put(&mut game, p, "Forest", Zone::Library);
    cast(&mut game, god, None);
    settle(&mut game);
    assert_eq!(stats(&game, god), (4, 4));
    assert!(game.keywords(god).contains(Keywords::FLYING));
    activate(&mut game, god, 0, &[]);
    pass_pair(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: drawn });
    settle(&mut game);
    let insect = game.controlled_token_ids(p).next().unwrap();
    let view = game.object_view(insect);
    assert!(view.has_subtype("Insect"));
    assert_eq!(view.colors, (1 << 1) | (1 << 3));
    assert_eq!(stats(&game, insect), (1, 1));
    assert!(
        view.keywords
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );

    game.change_controller(game.object_ref(god), p.other());
    cast(&mut game, dismissal, Some(Target::Card(god)));
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Graveyard);
    let grave = game.object_ref(god);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Hand);
    assert_eq!(game.object_view(god).owner, p);
    assert_ne!(game.object_ref(god), grave);
}

#[test]
fn scarab_god_samples_zombies_copies_a_creature_and_returns_at_end_step() {
    let p = Player::P1;
    let mut game = scenario(p);
    let god = put(&mut game, p, "The Scarab God", Zone::Hand);
    let zombie = put(&mut game, p, "Walking Corpse", Zone::Battlefield);
    let angel = put(&mut game, p.other(), "Serra Angel", Zone::Graveyard);
    let land = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    let dismissal = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, god, None);
    settle(&mut game);
    assert_eq!(stats(&game, god), (5, 5));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: god,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(angel));
    pay(&mut game);
    settle(&mut game);
    let copy = game.controlled_token_ids(p).next().unwrap();
    let copied = game.object_view(copy);
    assert_eq!(game.object_view(angel).zone, Zone::Exile);
    assert_eq!(stats(&game, copy), (4, 4));
    assert_eq!(game.object_mana_value(copy), 5);
    assert!(copied.has_subtype("Zombie"));
    assert!(!copied.has_subtype("Angel"));
    assert_eq!(copied.colors, 1 << 2);
    assert!(
        copied
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert!(game.on_battlefield(zombie));

    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert!(game.observe(p.other()).library_choice.is_none());
    for _ in 0..2 {
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Bottom,
                    ..
                }
            )
        });
    }
    game.state.players[p.index()].mana = [0, 0, 2, 0, 0, 1];
    cast(&mut game, dismissal, Some(Target::Card(god)));
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Hand);
}
