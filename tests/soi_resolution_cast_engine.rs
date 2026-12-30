//! Immediate casts bind the name of the original spell and pay the child separately.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "soi_support/resolution_cast.rs"]
mod fixture;
use fixture::{CHARGES, ECHO};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn owned(g: &mut Game, action: Action) {
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let checkpoint = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(actor, g.revision(), index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
}

fn grave_cast(g: &Game, id: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(id),
        face: CastFace::Normal,
    }
}

#[test]
fn hand_cast_name_filters_grave_targets_and_survives_countering_the_cast() {
    let provider = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ECHO)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let first = put(&mut game, player, "Think Twice", Zone::Graveyard);
        let second = put(&mut game, player, "Think Twice", Zone::Graveyard);
        let wrong = put(&mut game, player, "Divination", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Think Twice", Zone::Graveyard);
        let original = put(&mut game, player, "Think Twice", Zone::Hand);
        let counter = put(&mut game, player.other(), "Cancel", Zone::Hand);
        cast(&mut game, original, None);
        let targets: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::ChooseTarget { .. }))
            .collect();
        assert_eq!(targets, [target(first), target(second)]);
        reject(&mut game, target(wrong));
        reject(&mut game, target(foreign));
        owned(&mut game, target(second));
        assert_eq!(game.state.stack.len(), 2);
        let mut stale = game.clone();
        stale.move_object(second, Zone::Exile);
        stale.move_object(second, Zone::Graveyard);
        pass_pair(&mut stale);
        assert_eq!(stale.state.pending, Pending::Priority);
        assert_eq!(stale.state.stack.len(), 1);
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(original)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(original).zone, Zone::Graveyard);
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
        pass_pair(&mut game);
        let permitted = grave_cast(&game, second);
        for id in [first, wrong, foreign, original] {
            let forbidden = grave_cast(&game, id);
            reject(&mut game, forbidden);
        }
        let mut declined = game.clone();
        act(&mut declined, Action::FinishResolutionCasts);
        assert_eq!(declined.object_view(second).zone, Zone::Graveyard);
        reject(&mut declined, permitted.clone());
        let mut short = game.clone();
        short.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut short, permitted.clone());
        owned(&mut game, permitted);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        let cast = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.origin, Zone::Graveyard);
        assert_eq!(cast.method, CastMethod::Normal);
        assert_eq!(cast.payment, [0, 1, 0, 0, 0, 1]);
        assert!(!cast.exile_on_graveyard && !cast.spend_any_mana);
        act(&mut game, Action::FinishResolutionCasts);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn cast_face_matches_split_card_but_adventure_name_is_absent_in_the_graveyard() {
    let player = Player::P0;
    let provider = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ECHO)]);
    let mut game = scenario(player);
    spawn(&mut game, player, provider, Zone::Battlefield);
    let split = put(&mut game, player, "Thrash // Threat", Zone::Graveyard);
    let hand = put(&mut game, player, "Thrash // Threat", Zone::Hand);
    let adventure = put(&mut game, player, "Bonecrusher Giant", Zone::Hand);
    let giant = put(&mut game, player, "Bonecrusher Giant", Zone::Graveyard);
    let ally = put(&mut game, player, "Moss Viper", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceAdventure { card: adventure });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    pay(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.object_view(adventure).name, "Stomp");
    settle(&mut game);
    act(
        &mut game,
        Action::AnnounceSplit {
            card: hand,
            half: SplitHalf::Right,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    reject(&mut game, target(giant));
    act(&mut game, target(split));
    pass_pair(&mut game);
    let object = game.object_ref(split);
    assert!(
        game.legal_actions()
            .contains(&Action::CastExiledDuringResolution {
                object,
                face: CastFace::SplitRight,
            })
    );
    // The target shares the name Threat, but the permission allows either half.
    owned(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::SplitLeft,
        },
    );
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    act(&mut game, target(ally));
    act(&mut game, target(enemy));
    pay(&mut game);
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(split).zone, Zone::Graveyard);
    assert_eq!(game.controlled_token_ids(player).count(), 1);
}

fn activate_charges(game: &mut Game, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    pass_pair(game);
}

#[test]
fn live_charge_count_selects_only_matching_faces_from_the_private_hand() {
    let player = Player::P1;
    let provider = Card::from_name("Magistrate's Scepter").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &CHARGES)]);
    let mut game = scenario(player);
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    game.add_counter(source, CounterKind::Charge, 1);
    put(&mut game, player, "Moss Viper", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let split = put(&mut game, player, "Thrash // Threat", Zone::Hand);
    let adventure = put(&mut game, player, "Bonecrusher Giant", Zone::Hand);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    activate_charges(&mut game, source);
    assert_eq!(game.counter_count(source, CounterKind::Charge), 2);
    let view = game.observe(player.other());
    assert!(view.resolution_free_casts.is_none());
    assert!(
        view.objects
            .iter()
            .all(|o| ![split, adventure, creature].contains(&o.id))
    );
    let offer = |id, face| Action::CastFreeDuringResolution {
        object: game.object_ref(id),
        face,
    };
    let left = offer(split, CastFace::SplitLeft);
    let stomp = offer(adventure, CastFace::Adventure);
    let menu = game.legal_actions();
    assert!(menu.contains(&left) && menu.contains(&stomp));
    for action in [
        offer(split, CastFace::SplitRight),
        offer(adventure, CastFace::Normal),
        offer(creature, CastFace::Normal),
    ] {
        reject(&mut game, action);
    }
    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(adventure).zone, Zone::Hand);
    reject(&mut declined, stomp.clone());
    owned(&mut game, stomp);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    reject(&mut game, left);
    act(&mut game, Action::FinishResolutionCasts);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.face, CastFace::Adventure);
    assert_eq!(cast.payment, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(adventure).zone, Zone::Exile);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn free_hand_cast_can_discard_the_namesake_then_both_spells_pay_additional_costs() {
    let player = Player::P1;
    let artifact = Card::from_name("Magistrate's Scepter").unwrap();
    let enchantment = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &CHARGES), (enchantment, &ECHO)]);
    let mut game = scenario(player);
    let source = spawn(&mut game, player, artifact, Zone::Battlefield);
    spawn(&mut game, player, enchantment, Zone::Battlefield);
    // The other player's observer must not trigger for the caster.
    spawn(&mut game, player.other(), enchantment, Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Seize the Spoils",
        Zone::Graveyard,
    );
    game.add_counter(source, CounterKind::Charge, 2);
    let hand = put(&mut game, player, "Seize the Spoils", Zone::Hand);
    let namesake = put(&mut game, player, "Seize the Spoils", Zone::Hand);
    let fodder = put(&mut game, player, "Mountain", Zone::Hand);
    activate_charges(&mut game, source);
    let free = Action::CastFreeDuringResolution {
        object: game.object_ref(hand),
        face: CastFace::Normal,
    };
    owned(&mut game, free);
    let discard = game.object_ref(namesake);
    owned(&mut game, Action::ChooseAdditionalCost { object: discard });
    pay(&mut game);
    assert_eq!(game.object_view(namesake).zone, Zone::Graveyard);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
    act(&mut game, Action::FinishResolutionCasts);
    owned(&mut game, target(namesake));
    pass_pair(&mut game);
    let child = grave_cast(&game, namesake);
    let mut empty = game.clone();
    empty.move_object(fodder, Zone::Graveyard);
    reject(&mut empty, child.clone());
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    owned(&mut game, child);
    reject(&mut game, Action::ChooseAdditionalCost { object: discard });
    let object = game.object_ref(fodder);
    owned(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.controlled_token_ids(player).count(), 2);
}
