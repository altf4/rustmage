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

    let drawn = put(&mut game, p, "Mountain", Zone::Library);
    cast_half(&mut game, card, SplitHalf::Right, &[]);
    pass_pair(&mut game);
    let mut skip = game.clone();
    act(&mut skip, Action::DeclineEffectPayment);
    assert_eq!(skip.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(skip.object_view(owned).zone, Zone::Hand);
    assert_eq!(skip.object_view(drawn).zone, Zone::Library);

    act(&mut game, Action::Discard { card: owned });
    assert_eq!(game.object_view(owned).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    assert!(game.observe(p.other()).effect_choice.is_none());
    act(&mut game, Action::DeclineEffectPayment);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(owned).zone, Zone::Graveyard);
    assert_eq!(game.object_view(island).zone, Zone::Hand);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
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
    assert_eq!(
        game.state.players[p.index()].library.last(),
        Some(&creature)
    );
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
    assert_eq!(exile.actor(), Some(p.other()));
    let original = exile.clone();
    act(&mut exile, Action::SelectResolutionExile { object: first });
    assert_eq!(exile.object_view(cards[0]).zone, Zone::Hand);
    assert!(exile.observe(p).effect_choice.is_none());
    assert!(
        exile
            .observe(p)
            .objects
            .iter()
            .all(|object| !cards.contains(&object.id))
    );
    let [a, b, c] = cards.map(|card| Action::SelectResolutionExile {
        object: original.object_ref(card),
    });
    assert_eq!(
        exile.legal_actions(),
        [Action::Concede, b.clone(), c.clone()]
    );
    assert_eq!(original.legal_actions(), [Action::Concede, a, b, c]);
    assert_eq!(original.object_view(cards[0]).zone, Zone::Hand);
    act(&mut exile, Action::SelectResolutionExile { object: second });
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

#[test]
fn devotee_and_river_hoopoe_offer_repeatable_instant_speed_abilities() {
    let player = Player::P0;
    let mut game = scenario(player);
    let devotee = put(&mut game, player, "Devotee of Strength", Zone::Battlefield);
    let hoopoe = put(&mut game, player, "River Hoopoe", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [4; 6];
    activate(&mut game, devotee, 0, &[Target::Card(other)]);
    activate(&mut game, devotee, 0, &[Target::Card(devotee)]);
    game.state.players[player.index()].mana = [4; 6];
    activate(&mut game, hoopoe, 0, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, other), (4, 4));
    assert_eq!(stats(&game, devotee), (5, 4));
    assert_eq!(stats(&game, hoopoe), (1, 3));
    assert!(game.keywords(hoopoe).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn dune_diviner_uses_an_untapped_desert_separately_from_its_mana() {
    let player = Player::P0;
    let mut game = scenario(player);
    let diviner = put(&mut game, player, "Dune Diviner", Zone::Battlefield);
    let desert = put(
        &mut game,
        player,
        "Desert of the Indomitable",
        Zone::Battlefield,
    );
    let other_desert = put(
        &mut game,
        player.other(),
        "Desert of the Indomitable",
        Zone::Battlefield,
    );
    game.state.objects[diviner as usize].summoning_sick = true;
    game.state.players[player.index()].mana = [0; 6];
    let announce = Action::AnnounceActivate {
        card: diviner,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce.clone());
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    act(&mut game, announce);
    let desert_ref = game.object_ref(desert);
    act(
        &mut game,
        Action::ChooseAdditionalCost { object: desert_ref },
    );
    act(&mut game, Action::TapMana { card: land });
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(desert).tapped);
    assert!(game.object_view(land).tapped);
    assert!(!game.object_view(other_desert).tapped);
    assert!(!game.object_view(diviner).tapped);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn hour_of_promise_counts_its_two_new_tapped_deserts_before_creating_zombies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Hour of Promise", Zone::Hand);
    put(
        &mut game,
        player,
        "Desert of the Indomitable",
        Zone::Battlefield,
    );
    put(&mut game, player, "Desert of the True", Zone::Graveyard);
    let first = put(&mut game, player, "Desert of the Glorified", Zone::Library);
    let second = put(&mut game, player, "Desert of the Fervent", Zone::Library);
    let bear = put(&mut game, player, "Bear Cub", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: bear });
    act(&mut game, Action::ChooseSearch { card: first });
    let mut fewer = game.clone();
    act(&mut fewer, Action::FinishSearch);
    assert_eq!(fewer.controlled_token_ids(player).count(), 0);
    act(&mut game, Action::ChooseSearch { card: second });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert!([first, second].iter().all(|&id| {
        let view = game.object_view(id);
        view.zone == Zone::Battlefield && view.tapped
    }));
    let zombies: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(zombies.len(), 2);
    assert!(zombies.iter().all(|&id| stats(&game, id) == (2, 2)));
}

#[test]
fn majestic_myriarch_defines_its_power_and_snapshots_only_its_combat_donors() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hero = put(&mut game, player, "Majestic Myriarch", Zone::Hand);
    let donor = put(&mut game, player, "Warden of Evos Isle", Zone::Battlefield);
    put(&mut game, player, "Knight of Grace", Zone::Battlefield);
    put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    assert_eq!(stats(&game, hero), (4, 4));
    cast(&mut game, hero, None);
    settle(&mut game);
    assert_eq!(stats(&game, hero), (6, 6));
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    settle(&mut game);
    assert!(game.keywords(hero).contains(Keywords::FLYING));
    assert!(!game.keywords(hero).contains(Keywords::VIGILANCE));
    assert!(
        game.keywords(hero)
            .contains(Keywords::hexproof_from_color(ChoiceColor::Black))
    );
    assert!(!game.keywords(hero).contains(Keywords::HEXPROOF));
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(donor)));
    settle(&mut game);
    assert_eq!(stats(&game, hero), (4, 4));
    assert!(game.keywords(hero).contains(Keywords::FLYING));
}

#[test]
fn pride_sovereign_grows_with_other_cats_and_exerts_for_lifelink_tokens() {
    let player = Player::P0;
    let mut game = scenario(player);
    let pride = put(&mut game, player, "Pride Sovereign", Zone::Battlefield);
    put(&mut game, player, "Feral Prowler", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Feral Prowler",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, pride), (3, 3));
    activate(&mut game, pride, 0, &[]);
    settle(&mut game);
    let cats: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(cats.len(), 2);
    assert!(
        cats.iter()
            .all(|&cat| stats(&game, cat) == (1, 1)
                && game.keywords(cat).contains(Keywords::LIFELINK))
    );
    assert_eq!(stats(&game, pride), (5, 5));
    assert!(game.object_view(pride).tapped);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(game.object_view(pride).tapped);
}

#[test]
fn quarry_beetle_offers_an_independent_optional_return_of_a_targeted_land() {
    let player = Player::P0;
    let mut game = scenario(player);
    let beetle = put(&mut game, player, "Quarry Beetle", Zone::Hand);
    let own = put(&mut game, player, "Forest", Zone::Graveyard);
    let other = put(&mut game, player.other(), "Mountain", Zone::Graveyard);
    cast(&mut game, beetle, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    target(&mut game, Target::Card(own));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(own).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&game, beetle), (4, 5));
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert!(!game.object_view(own).tapped);
}

#[test]
fn ramunap_excavator_moves_the_desert_condition_without_granting_extra_land_plays() {
    let player = Player::P0;
    let mut game = scenario(player);
    let naga = put(&mut game, player, "Sidewinder Naga", Zone::Battlefield);
    let hydra = put(&mut game, player, "Ramunap Hydra", Zone::Battlefield);
    let first = put(
        &mut game,
        player,
        "Desert of the Indomitable",
        Zone::Graveyard,
    );
    let second = put(&mut game, player, "Desert of the Fervent", Zone::Graveyard);
    put(
        &mut game,
        player.other(),
        "Desert of the Glorified",
        Zone::Battlefield,
    );
    let excavator = put(&mut game, player, "Ramunap Excavator", Zone::Hand);
    assert_eq!(stats(&game, naga), (4, 2));
    assert!(game.keywords(naga).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, hydra), (4, 4));
    assert!(
        game.keywords(hydra).contains(
            Keywords::VIGILANCE
                .union(Keywords::REACH)
                .union(Keywords::TRAMPLE)
        )
    );
    reject(&mut game, Action::PlayLand { card: first });
    cast(&mut game, excavator, None);
    settle(&mut game);
    act(&mut game, Action::PlayLand { card: first });
    assert_eq!(stats(&game, hydra), (5, 5));
    assert_eq!(stats(&game, naga), (4, 2));
    reject(&mut game, Action::PlayLand { card: second });
    game.move_object(second, Zone::Exile);
    assert_eq!(stats(&game, hydra), (4, 4));
    game.move_object(first, Zone::Exile);
    assert_eq!(stats(&game, hydra), (3, 3));
    assert_eq!(stats(&game, naga), (3, 2));
    assert!(!game.keywords(naga).contains(Keywords::TRAMPLE));
}

#[test]
fn rhonass_last_stand_makes_the_snake_and_locks_only_its_next_land_untap() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Rhonas's Last Stand", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, spell, None);
    settle(&mut game);
    let snakes: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(snakes.len(), 1);
    assert_eq!(stats(&game, snakes[0]), (5, 4));
    assert!(!game.object_view(forest).tapped);
    let late = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: late });
    for card in [forest, late, elf] {
        act(&mut game, Action::TapMana { card });
    }
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(game.object_view(forest).tapped);
    assert!(game.object_view(late).tapped);
    assert!(!game.object_view(elf).tapped);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.object_view(forest).tapped);
    assert!(!game.object_view(late).tapped);
}

#[test]
fn sifter_wurm_scries_before_it_reveals_a_combined_split_mana_value() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wurm = put(&mut game, player, "Sifter Wurm", Zone::Hand);
    let top = put(&mut game, player, "Rhonas's Last Stand", Zone::Library);
    let high = put(&mut game, player, "Refuse // Cooperate", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    cast(&mut game, wurm, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).last_library_reveal.is_none());
    for (card, destination) in [
        (high, LibraryDestination::Top),
        (top, LibraryDestination::Bottom),
        (forest, LibraryDestination::Bottom),
    ] {
        act(&mut game, Action::ArrangeLibrary { card, destination });
    }
    assert_eq!(stats(&game, wurm), (7, 7));
    assert!(game.keywords(wurm).contains(Keywords::TRAMPLE));
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&high)
    );
    let reveal = game.observe(player.other()).last_library_reveal.unwrap();
    assert_eq!(reveal.revealed.card, game.object_view(high).card);
    assert_eq!(reveal.revealed.object, RevealedLibraryCard::FACE_ONLY);
    assert_eq!(game.state.players[player.index()].life, 27);
}

#[test]
fn tenacious_hunter_notices_opposing_creatures_and_loses_keywords_when_they_leave() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hunter = put(&mut game, player, "Tenacious Hunter", Zone::Hand);
    let witness = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let grind = put(&mut game, player, "Grind // Dust", Zone::Hand);
    let flags = Keywords::VIGILANCE.union(Keywords::DEATHTOUCH);
    cast(&mut game, hunter, None);
    settle(&mut game);
    assert_eq!(stats(&game, hunter), (4, 4));
    assert!(!game.keywords(hunter).intersects(flags));
    cast_half(&mut game, grind, SplitHalf::Left, &[Target::Card(witness)]);
    settle(&mut game);
    assert_eq!(game.counter_count(witness, CounterKind::MinusOne), 1);
    assert!(game.keywords(hunter).contains(flags));
    cast_half(&mut game, grind, SplitHalf::Right, &[Target::Card(witness)]);
    settle(&mut game);
    assert_eq!(game.object_view(witness).zone, Zone::Exile);
    assert!(!game.keywords(hunter).intersects(flags));
}

#[test]
fn uncage_the_menagerie_restricts_exact_x_and_distinct_names() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Uncage the Menagerie", Zone::Hand);
    let first = put(&mut game, player, "Bear Cub", Zone::Library);
    let duplicate = put(&mut game, player, "Bear Cub", Zone::Library);
    let second = put(&mut game, player, "Quirion Dryad", Zone::Library);
    let wrong = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let noncreature = put(&mut game, player, "Negate", Zone::Library);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    for card in [wrong, noncreature] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: first });
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    assert!(game.observe(player.other()).search_choice.is_none());
    act(&mut game, Action::ChooseSearch { card: second });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(duplicate).zone, Zone::Library);
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
}

#[test]
fn avid_reclaimer_selects_blue_or_green_and_counts_one_effective_nissa() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elf = put(&mut game, player, "Avid Reclaimer", Zone::Battlefield);
    let vivien = put(&mut game, player, "Vivien Reid", Zone::Hand);
    cast(&mut game, vivien, None);
    settle(&mut game);
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 5);
    let mana = |production| Action::ActivateMana {
        card: elf,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    };
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, mana([0, 0, 0, 0, 0, 1]));
    let mut no_nissa = game.clone();
    act(&mut no_nissa, mana([0, 1, 0, 0, 0, 0]));
    assert_eq!(no_nissa.state.players[player.index()].life, 20);
    assert_eq!(
        no_nissa.state.players[player.index()].mana,
        [0, 1, 0, 0, 0, 0]
    );
    game.state.players[player.index()].mana = [8; 6];
    for name in ["Nissa, Who Shakes the World", "Nissa, Genesis Mage"] {
        let nissa = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, nissa, None);
        settle(&mut game);
        assert_eq!(game.object_view(nissa).zone, Zone::Battlefield);
    }
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, mana([0, 0, 0, 0, 1, 0]));
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 1, 0]);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert!(game.state.stack.is_empty());
}

#[test]
fn hope_tender_exerts_to_untap_two_distinct_lands_and_skips_its_next_untap() {
    let player = Player::P0;
    let mut game = scenario(player);
    let tender = put(&mut game, player, "Hope Tender", Zone::Battlefield);
    let first = put(&mut game, player, "Forest", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Island", Zone::Battlefield);
    for id in [first, other] {
        game.state.objects[id as usize].tapped = true;
    }
    let mut one = game.clone();
    activate(&mut one, tender, 0, &[Target::Card(other)]);
    settle(&mut one);
    assert!(!one.object_view(other).tapped);
    assert!(one.object_view(first).tapped);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: tender,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    target(&mut game, Target::Card(first));
    reject(&mut game, Action::FinishTargets);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    target(&mut game, Target::Card(other));
    pay(&mut game);
    settle(&mut game);
    assert!(!game.object_view(first).tapped);
    assert!(!game.object_view(other).tapped);
    assert!(game.object_view(tender).tapped);
    for branch in [&mut one, &mut game] {
        branch.begin_step(Step::Cleanup);
        branch.finish_cleanup();
        branch.begin_step(Step::Cleanup);
        branch.finish_cleanup();
    }
    assert!(!one.object_view(tender).tapped);
    assert!(game.object_view(tender).tapped);
}

#[test]
fn nissas_defeat_checks_effective_forest_and_draws_only_for_a_nissa_planeswalker() {
    let player = Player::P0;
    let mut game = scenario(player);
    let defeat = put(&mut game, player, "Nissa's Defeat", Zone::Hand);
    let forest = put(
        &mut game,
        player.other(),
        "Stomping Ground",
        Zone::Battlefield,
    );
    let not_forest = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    let nissa = put(
        &mut game,
        player.other(),
        "Nissa, Who Shakes the World",
        Zone::Battlefield,
    );
    let other_walker = put(&mut game, player.other(), "Vivien Reid", Zone::Battlefield);
    for walker in [nissa, other_walker] {
        game.add_counter(walker, CounterKind::Loyalty, 5);
    }
    for (card, indestructible, draws, zone) in [
        (forest, false, 0, Zone::Graveyard),
        (other_walker, false, 0, Zone::Graveyard),
        (nissa, false, 1, Zone::Graveyard),
        (nissa, true, 1, Zone::Battlefield),
    ] {
        let mut branch = game.clone();
        if indestructible {
            branch.state.objects[card as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        act(&mut branch, Action::AnnounceCast { card: defeat });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(not_forest),
            },
        );
        target(&mut branch, Target::Card(card));
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, zone);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            draws
        );
    }
}

#[test]
fn nissas_encouragement_finds_three_exact_names_across_both_zones() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Nissa's Encouragement", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Graveyard);
    let duplicate = put(&mut game, player, "Forest", Zone::Library);
    let behemoth = put(&mut game, player, "Brambleweft Behemoth", Zone::Library);
    let nissa = put(&mut game, player, "Nissa, Genesis Mage", Zone::Graveyard);
    let wrong = put(&mut game, player, "Stomping Ground", Zone::Graveyard);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: forest });
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    act(&mut game, Action::ChooseSearch { card: behemoth });
    assert!(game.observe(player.other()).search_choice.is_none());
    act(&mut game, Action::ChooseSearch { card: nissa });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert!(
        [forest, behemoth, nissa]
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Hand)
    );
    assert_eq!(game.object_view(duplicate).zone, Zone::Library);
}

#[test]
fn obelisk_spider_places_a_combat_counter_and_drains_only_for_its_players_placements() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spider = put(&mut game, player, "Obelisk Spider", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    assert!(game.keywords(spider).contains(Keywords::REACH));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: spider });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: victim,
            attacker: spider,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(victim, CounterKind::MinusOne), 1);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 19);

    let grind = put(&mut game, player.other(), "Grind // Dust", Zone::Hand);
    game.state.players[player.other().index()].mana = [8; 6];
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.begin_step(Step::Main1);
    game.give_priority();
    game.state.players[player.other().index()].mana = [8; 6];
    cast_half(&mut game, grind, SplitHalf::Left, &[Target::Card(ally)]);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 1);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 19);
}

#[test]
fn resilient_khenra_uses_departure_power_and_its_eternalized_copys_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let khenra = put(&mut game, player, "Resilient Khenra", Zone::Hand);
    let other = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let growth = put(&mut game, player.other(), "Giant Growth", Zone::Hand);
    let murder = put(&mut game, player.other(), "Murder", Zone::Hand);
    cast(&mut game, khenra, None);
    pass_pair(&mut game);
    target(&mut game, Target::Card(other));
    act(&mut game, Action::Pass);
    cast(&mut game, growth, Some(Target::Card(khenra)));
    pass_pair(&mut game);
    assert_eq!(stats(&game, khenra), (5, 5));

    let mut live = game.clone();
    pass_pair(&mut live);
    act(&mut live, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&live, other), (8, 8));

    act(&mut game, Action::Pass);
    cast(&mut game, murder, Some(Target::Card(khenra)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(khenra).zone, Zone::Graveyard);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(stats(&declined, other), (3, 3));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&game, other), (8, 8));

    activate(&mut game, khenra, 0, &[]);
    assert_eq!(game.object_view(khenra).zone, Zone::Exile);
    pass_pair(&mut game);
    let copy = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(stats(&game, copy), (4, 4));
    assert_eq!(game.object_mana_value(copy), 0);
    assert_eq!(game.object_view(copy).colors, 1 << 2);
    target(&mut game, Target::Card(other));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&game, other), (12, 12));
}

#[test]
fn rhonass_stalwart_and_resolute_survivors_use_actual_attack_exertions() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stalwart = put(&mut game, player, "Rhonas's Stalwart", Zone::Battlefield);
    let survivors = put(&mut game, player, "Resolute Survivors", Zone::Battlefield);
    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: stalwart });
    act(&mut game, Action::Attack { card: survivors });
    act(&mut game, Action::FinishAttackers);
    let mut ordinary = game.clone();
    for _ in 0..2 {
        act(&mut ordinary, Action::ChooseAttackExert { exert: false });
        act(&mut game, Action::ChooseAttackExert { exert: true });
    }
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut game);
    assert_eq!(stats(&ordinary, stalwart), (2, 2));
    assert_eq!(stats(&game, stalwart), (3, 3));
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker: stalwart,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: big,
            attacker: stalwart,
        },
    );
}

#[test]
fn unraveling_mummy_grants_either_keyword_only_to_attacking_zombies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mummy = put(&mut game, player, "Unraveling Mummy", Zone::Battlefield);
    let zombie = put(&mut game, player, "Walking Corpse", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let announce = Action::AnnounceActivate {
        card: mummy,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce.clone());
    begin_combat(&mut game);
    for card in [zombie, bear] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    game.state.players[player.index()].mana = [8; 6];
    act(&mut game, announce);
    for card in [mummy, bear] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target(&mut game, Target::Card(zombie));
    pay(&mut game);
    activate(&mut game, mummy, 1, &[Target::Card(zombie)]);
    settle(&mut game);
    assert!(
        game.keywords(zombie)
            .contains(Keywords::LIFELINK.union(Keywords::DEATHTOUCH))
    );
    assert!(
        !game
            .keywords(mummy)
            .intersects(Keywords::LIFELINK.union(Keywords::DEATHTOUCH))
    );
}

#[test]
fn samut_grants_double_strike_divides_damage_and_searches_both_permanent_kinds() {
    let player = Player::P0;
    let mut game = scenario(player);
    let samut = put(&mut game, player, "Samut, the Tested", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let beast = put(&mut game, player, "Brambleweft Behemoth", Zone::Library);
    let walker = put(&mut game, player, "Vivien Reid", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    cast(&mut game, samut, None);
    settle(&mut game);
    assert_eq!(game.counter_count(samut, CounterKind::Loyalty), 4);

    let mut grant = game.clone();
    activate(&mut grant, samut, 0, &[Target::Card(ally)]);
    settle(&mut grant);
    assert!(grant.keywords(ally).contains(Keywords::DOUBLE_STRIKE));
    assert_eq!(grant.counter_count(samut, CounterKind::Loyalty), 5);

    let mut divide = game.clone();
    act(
        &mut divide,
        Action::AnnounceActivate {
            card: samut,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    target(&mut divide, Target::Card(enemy));
    target(&mut divide, Target::Player(player.other()));
    let assign = Action::AllocateTargetAmount { amount: 1 };
    while divide.legal_actions().contains(&assign) {
        act(&mut divide, assign.clone());
    }
    if matches!(divide.state.pending, Pending::PayCosts { .. }) {
        pay(&mut divide);
    }
    settle(&mut divide);
    assert_eq!(divide.object_view(enemy).damage, 1);
    assert_eq!(divide.state.players[player.other().index()].life, 19);
    assert_eq!(divide.counter_count(samut, CounterKind::Loyalty), 2);

    game.add_counter(samut, CounterKind::Loyalty, 4);
    activate(&mut game, samut, 2, &[]);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: forest });
    act(&mut game, Action::ChooseSearch { card: beast });
    act(&mut game, Action::ChooseSearch { card: walker });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(beast).zone, Zone::Battlefield);
    assert_eq!(game.object_view(walker).zone, Zone::Battlefield);
    assert_eq!(game.object_view(forest).zone, Zone::Library);
    assert!(!game.object_view(beast).tapped);
}

#[test]
fn driven_and_despair_grant_exact_creature_cohorts_two_combat_triggers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Driven // Despair", Zone::Hand);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let hand = ["Forest", "Mountain"].map(|name| put(&mut game, player.other(), name, Zone::Hand));
    cast_half(&mut game, spell, SplitHalf::Left, &[]);
    settle(&mut game);
    let late_between = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    cast(&mut game, late_between, None);
    settle(&mut game);
    cast_half(&mut game, spell, SplitHalf::Right, &[]);
    settle(&mut game);
    let late_after = put(&mut game, player, "Walking Corpse", Zone::Hand);
    cast(&mut game, late_after, None);
    settle(&mut game);

    for card in [first, second] {
        assert!(
            game.keywords(card)
                .contains(Keywords::TRAMPLE.union(Keywords::MENACE))
        );
    }
    assert!(!game.keywords(late_between).contains(Keywords::TRAMPLE));
    assert!(game.keywords(late_between).contains(Keywords::MENACE));
    for card in [foe, late_after] {
        assert!(
            !game
                .keywords(card)
                .intersects(Keywords::TRAMPLE.union(Keywords::MENACE))
        );
    }
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    begin_combat(&mut game);
    for card in [first, second] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    let grants: Vec<_> = game
        .state
        .ordering_triggers
        .iter()
        .chain(&game.state.pending_triggers)
        .chain(&game.state.stack)
        .filter_map(|item| item.attachment_trigger.as_deref())
        .collect();
    assert_eq!(grants.len(), 4);
    for grant in grants {
        assert_eq!(grant.defender, Some(player.other()));
        assert!([first, second].contains(&grant.recipient.card));
    }
    for _ in 0..24 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
        {
            break;
        }
        match &game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            Pending::EffectDiscard { .. } => choose(
                &mut game,
                |a| matches!(a,Action::Discard {card} if hand.contains(card)),
            ),
            Pending::Priority => act(&mut game, Action::Pass),
            other => panic!("unexpected combat continuation {other:?}"),
        }
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[player.other().index()].life, 16);
    assert!(
        hand.into_iter()
            .all(|card| game.object_view(card).zone == Zone::Graveyard)
    );
}

#[test]
fn nissa_genesis_mage_untaps_a_target_union_once_and_recruits_from_ten() {
    let player = Player::P0;
    let mut game = scenario(player);
    let nissa = put(&mut game, player, "Nissa, Genesis Mage", Zone::Hand);
    let living = put(
        &mut game,
        player,
        "Nissa, Who Shakes the World",
        Zone::Battlefield,
    );
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let recruit = put(&mut game, player, "Harrier Naga", Zone::Library);
    let land = put(&mut game, player, "Desert of the True", Zone::Library);
    let other = put(&mut game, player, "Opt", Zone::Library);
    activate(&mut game, living, 0, &[Target::Card(forest)]);
    settle(&mut game);
    assert!(game.is_creature(forest));
    cast(&mut game, nissa, None);
    settle(&mut game);
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 5);

    let mut untap = game.clone();
    act(&mut untap, Action::TapMana { card: forest });
    act(&mut untap, Action::TapMana { card: plains });
    untap.add_counter(forest, CounterKind::Stun, 1);
    act(
        &mut untap,
        Action::AnnounceActivate {
            card: nissa,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    target(&mut untap, Target::Card(forest));
    act(&mut untap, Action::FinishTargets);
    target(&mut untap, Target::Card(forest));
    target(&mut untap, Target::Card(plains));
    if matches!(untap.state.pending, Pending::PayCosts { .. }) {
        pay(&mut untap);
    }
    settle(&mut untap);
    assert_eq!(untap.counter_count(nissa, CounterKind::Loyalty), 7);
    assert_eq!(untap.counter_count(forest, CounterKind::Stun), 0);
    assert!(untap.object_view(forest).tapped);
    assert!(!untap.object_view(plains).tapped);

    let mut boost = game.clone();
    activate(&mut boost, nissa, 1, &[Target::Card(creature)]);
    settle(&mut boost);
    assert_eq!(stats(&boost, creature), (8, 8));
    assert_eq!(boost.counter_count(nissa, CounterKind::Loyalty), 2);

    game.add_counter(nissa, CounterKind::Loyalty, 6);
    let random = game.state.rng.0;
    activate(&mut game, nissa, 2, &[]);
    pass_pair(&mut game);
    let viewer = game.observe(player);
    assert_eq!(
        viewer.library_selection.as_ref().unwrap().remaining.len(),
        10
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: other });
    for card in [recruit, land] {
        act(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(recruit).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(other).zone, Zone::Library);
    assert_ne!(game.state.rng.0, random);
    assert_eq!(stats(&game, recruit), (3, 3));
    assert_eq!(game.keywords(recruit), Keywords::NONE);
}

#[test]
fn canonical_ambuscade_grows_its_own_creature_before_one_sided_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Ambuscade", Zone::Hand);
    let ours = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    target(&mut game, Target::Card(ours));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    target(&mut game, Target::Card(theirs));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, ours), (3, 2));
    assert_eq!(game.object_view(ours).damage, 0);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
}

#[test]
fn canonical_feral_prowler_draws_only_when_it_dies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cat = put(&mut game, player, "Feral Prowler", Zone::Hand);
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    let exiling = put(&mut game, player, "Final Death", Zone::Hand);
    let top = put(&mut game, player, "Forest", Zone::Library);
    cast(&mut game, cat, None);
    settle(&mut game);
    assert_eq!(stats(&game, cat), (1, 3));
    let mut exile = game.clone();
    cast(&mut exile, exiling, Some(Target::Card(cat)));
    settle(&mut exile);
    assert_eq!(exile.object_view(cat).zone, Zone::Exile);
    assert_eq!(exile.state.players[player.index()].cards_drawn_this_turn, 0);

    cast(&mut game, murder, Some(Target::Card(cat)));
    settle(&mut game);
    assert_eq!(game.object_view(cat).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn canonical_hour_green_creatures_enter_with_exact_printed_stats_and_keywords() {
    let player = Player::P0;
    for (name, pt, keywords) in [
        (
            "Bitterbow Sharpshooters",
            (4, 4),
            Keywords::REACH.union(Keywords::VIGILANCE),
        ),
        ("Brambleweft Behemoth", (6, 6), Keywords::TRAMPLE),
        ("Harrier Naga", (3, 3), Keywords::NONE),
        ("Rampaging Hippo", (5, 6), Keywords::TRAMPLE),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield, "{name}");
        assert_eq!(stats(&game, creature), pt, "{name}");
        assert_eq!(game.keywords(creature), keywords, "{name}");
    }
}
