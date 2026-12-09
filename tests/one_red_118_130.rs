//! The first red Phyrexia cards and their inherited interaction.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn all_will_be_one_uses_axioms_combined_entry_counters_and_opposing_targets() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "All Will Be One", Zone::Battlefield);
    let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let engraver = put(&mut game, player, "Axiom Engraver", Zone::Hand);
    cast(&mut game, engraver, None);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(engraver, CounterKind::Oil), 2);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).damage, 2);
}

#[test]
fn axiom_engraver_taps_with_oil_and_discards_the_chosen_hand_card_as_cost() {
    let player = Player::P1;
    let mut game = scenario(player);
    let engraver = put(&mut game, player, "Axiom Engraver", Zone::Hand);
    cast(&mut game, engraver, None);
    settle(&mut game);
    let cost = Counters::of(CounterKind::Oil, 1);
    let activation = Action::AnnounceActivate {
        card: engraver,
        ability: 0,
        counter_payment: cost,
    };
    let discarded = put(&mut game, player, "Mountain", Zone::Hand);
    let retained = put(&mut game, player, "Shock", Zone::Hand);
    let foreign = put(&mut game, player.other(), "Mountain", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, activation.clone());
    game.state.objects[engraver as usize].summoning_sick = false;
    act(&mut game, activation.clone());
    let object = game.object_ref(foreign);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(engraver);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    assert_eq!(game.counter_count(engraver, CounterKind::Oil), 2);
    assert!(!game.object_view(engraver).tapped);
    let object = game.object_ref(discarded);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(engraver).tapped);
    assert_eq!(game.counter_count(engraver, CounterKind::Oil), 1);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(game.object_view(retained).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Hand);
    assert_eq!(game.hand_count(player), 1);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 2);
    reject(&mut game, activation);
}

#[test]
fn bladegraft_reduces_batterfist_and_its_exact_equip_then_sleeper_destroys_all() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let aspirant = put(&mut game, player, "Bladegraft Aspirant", Zone::Battlefield);
    let equipment = put(&mut game, player, "Barbed Batterfist", Zone::Hand);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let mantle = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let spare = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let sleeper = put(&mut game, player, "Awaken the Sleeper", Zone::Hand);
    assert!(game.keywords(aspirant).contains(Keywords::MENACE));
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, equipment, None);
    settle(&mut game);
    let rebel = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(rebel))
    );
    assert_eq!(stats(&game, rebel), (3, 1));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rebel),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(aspirant),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(aspirant))
    );
    assert_eq!(stats(&game, aspirant), (3, 2));
    assert_eq!(stats(&game, rebel), (2, 2));

    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
    for id in [equipment, mantle] {
        assert!(game.attach_equipment(game.object_ref(id), game.object_ref(enemy)));
    }
    game.state.objects[enemy as usize].tapped = true;
    cast(&mut game, sleeper, Some(Target::Card(enemy)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(enemy).controller, player);
    assert!(!game.object_view(enemy).tapped);
    assert!(game.keywords(enemy).contains(Keywords::HASTE));
    let mut keep = game.clone();
    act(&mut keep, Action::ChooseOptional { accept: false });
    assert!(keep.on_battlefield(equipment));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(equipment).zone, Zone::Graveyard);
    assert_eq!(game.object_view(mantle).zone, Zone::Graveyard);
    assert!(game.on_battlefield(spare));
}

#[test]
fn scamp_sacrifices_after_combat_and_uses_its_reprint_boost_at_death() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let scamp = put(&mut game, player, "Cacophony Scamp", Zone::Battlefield);
    let boost = put(&mut game, player, "Blazing Crescendo", Zone::Hand);
    let top = put(&mut game, player, "Mountain", Zone::Library);
    game.state.players[opponent.index()].poison_counters = 1;
    cast(&mut game, boost, Some(Target::Card(scamp)));
    settle(&mut game);
    assert_eq!(stats(&game, scamp), (4, 2));
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    let mut next_turn = game.clone();
    next_turn.finish_cleanup();
    next_turn.finish_cleanup();
    assert_eq!(next_turn.state.active, player);
    next_turn.state.step = Step::Main1;
    next_turn.state.priority = player;
    let land = Action::PlayLand { card: top };
    let mut expired = next_turn.clone();
    expired.finish_cleanup();
    expired.state.active = player;
    expired.state.priority = player;
    expired.state.step = Step::Main1;
    reject(&mut expired, land.clone());
    act(&mut next_turn, land);
    assert_eq!(next_turn.object_view(top).zone, Zone::Battlefield);
    let source = game.damage_source(scamp);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(opponent),
        amount: 4,
        combat: true,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.prepare_triggers();
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(decline.on_battlefield(scamp));
    let object = game.object_ref(scamp);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(scamp).zone, Zone::Graveyard);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 12);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 2);
}

#[test]
fn hellraiser_copies_only_the_exact_eligible_random_exile() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Mountain", Zone::Graveyard);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, player, "Shock", Zone::Graveyard);
    let dragon = put(&mut game, player, "Capricious Hellraiser", Zone::Hand);
    cast(&mut game, dragon, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    for card in [land, creature, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    let invalid = game.object_ref(land);
    reject(&mut game, Action::ChooseEffectObject { object: invalid });
    let original = game.object_ref(spell);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
    let offer = game.observe(player).resolution_free_casts.unwrap();
    let [copy] = offer.remaining.as_slice() else {
        panic!("expected one copy offer")
    };
    assert_ne!(*copy, original);
    assert_eq!(
        game.object_view(copy.card).card,
        game.object_view(spell).card
    );
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn fuseling_and_reservoir_read_oil_at_the_right_boundaries() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let reservoir = put(&mut game, player, "Churning Reservoir", Zone::Battlefield);
    let fuseling = put(&mut game, player, "Exuberant Fuseling", Zone::Hand);
    let opposing = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let action = Action::AnnounceActivate {
        card: reservoir,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, action.clone());
    cast(&mut game, fuseling, None);
    settle(&mut game);
    assert_eq!(stats(&game, fuseling), (1, 1));
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    game.move_object(artifact, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, fuseling), (2, 1));
    reject(&mut game, action.clone());

    game.add_counter(opposing, CounterKind::Oil, 1);
    game.move_object(opposing, Zone::Graveyard);
    act(&mut game, action);
    pay(&mut game);
    settle(&mut game);
    let goblin = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(stats(&game, goblin), (1, 1));
    assert!(game.has_subtype(goblin, "Phyrexian"));
}
