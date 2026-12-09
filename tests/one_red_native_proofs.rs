//! Native rules scenarios for the remaining red cards.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn chimney_rabble_attacks_on_entry_and_creates_a_red_phyrexian_goblin() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Chimney Rabble", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
    cast(&mut game, source, None);
    settle(&mut game);

    let rabble = game.object_view(source);
    assert_eq!((rabble.power, rabble.toughness, rabble.colors), (3, 3, 8));
    assert!(rabble.has_subtype("Phyrexian"));
    assert!(rabble.has_subtype("Goblin"));
    assert!(rabble.has_subtype("Warrior"));
    assert!(rabble.summoning_sick && rabble.keywords.contains(Keywords::HASTE));
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let goblin = game.object_view(tokens[0]);
    assert_eq!((goblin.power, goblin.toughness, goblin.colors), (1, 1, 8));
    assert!(
        goblin.is_creature() && goblin.has_subtype("Phyrexian") && goblin.has_subtype("Goblin")
    );
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::Attack { card: goblin.id });
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    assert!(game.object_view(source).tapped);
}

#[test]
fn dragonwing_glider_equips_its_red_rebel_then_moves_its_stats_and_keywords() {
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Dragonwing Glider", Zone::Hand);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let rival = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 3];
    cast(&mut game, source, None);
    settle(&mut game);

    let glider = game.object_view(source);
    assert!(glider.has_subtype("Equipment"));
    let rebel = glider.attached_to.unwrap();
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens, vec![rebel.card]);
    let token = game.object_view(rebel.card);
    assert_eq!((token.power, token.toughness, token.colors), (4, 4, 8));
    assert!(token.is_creature() && token.has_subtype("Rebel"));
    let bonuses = Keywords::FLYING.union(Keywords::HASTE);
    assert!(token.keywords.contains(bonuses));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    let equip = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[player.index()].mana = [1, 0, 0, 1, 0, 3];
    reject(&mut game, equip.clone());
    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 3];
    let mut wrong_step = game.clone();
    wrong_step.state.step = Step::End;
    reject(&mut wrong_step, equip.clone());
    act(&mut game, equip);
    reject(&mut game, target(rival));
    act(&mut game, target(ally));
    pay(&mut game);
    settle(&mut game);

    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(
        game.object_view(source).attached_to,
        Some(game.object_ref(ally))
    );
    assert_eq!(stats(&game, ally), (4, 4));
    assert!(game.keywords(ally).contains(bonuses));
    assert_eq!(stats(&game, rebel.card), (2, 2));
    assert!(!game.keywords(rebel.card).contains(Keywords::FLYING));
    assert!(!game.keywords(rebel.card).contains(Keywords::HASTE));
}

#[test]
fn molten_rebuke_can_damage_destroy_or_do_both_with_independent_targets() {
    let player = Player::P0;
    let mut base = scenario(player);
    let creature = put(
        &mut base,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    base.add_counter(creature, CounterKind::PlusOne, 4);
    let walker = put(
        &mut base,
        player.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    base.add_counter(walker, CounterKind::Loyalty, 6);
    let equipment = put(&mut base, player.other(), "Short Bow", Zone::Battlefield);
    let artifact = put(&mut base, player.other(), "Candy Trail", Zone::Battlefield);
    let source = put(&mut base, player, "Molten Rebuke", Zone::Hand);
    base.state.players[player.index()].mana = [0, 0, 0, 1, 0, 4];

    for mode in 0..3 {
        let mut game = base.clone();
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseMode { mode });
        if mode != 1 {
            reject(&mut game, target(equipment));
            act(&mut game, target(if mode == 0 { creature } else { walker }));
        }
        if mode != 0 {
            reject(&mut game, target(artifact));
            act(&mut game, target(equipment));
        }
        pay(&mut game);
        if mode == 2 {
            let mut stale = game.clone();
            stale.move_object(equipment, Zone::Exile);
            settle(&mut stale);
            assert_eq!(stale.counter_count(walker, CounterKind::Loyalty), 1);
            assert_eq!(stale.object_view(equipment).zone, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(creature).damage,
            if mode == 0 { 5 } else { 0 }
        );
        assert_eq!(
            game.counter_count(walker, CounterKind::Loyalty),
            if mode == 2 { 1 } else { 6 }
        );
        assert_eq!(
            game.object_view(equipment).zone,
            if mode == 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

#[test]
fn oxidda_finisher_discounts_only_own_battlefield_equipment_and_has_trample() {
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, player, "Barbed Batterfist", Zone::Battlefield);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    put(&mut game, player, "Short Bow", Zone::Hand);
    put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let source = put(&mut game, player, "Oxidda Finisher", Zone::Hand);

    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: source });
    game.state.players[player.index()].mana = [1, 0, 0, 1, 0, 3];
    reject(&mut game, Action::AnnounceCast { card: source });
    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 3];
    cast(&mut game, source, None);
    settle(&mut game);

    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    let finisher = game.object_view(source);
    assert_eq!(finisher.zone, Zone::Battlefield);
    assert_eq!((finisher.power, finisher.toughness), (7, 5));
    assert!(finisher.has_subtype("Ogre") && finisher.has_subtype("Rebel"));
    assert!(finisher.keywords.contains(Keywords::TRAMPLE));
}
