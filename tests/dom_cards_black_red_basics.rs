//! Dominaria black and red bodies, combat rules, and exact paid kickers.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn cast_kicker(game: &mut Game, card: CardId, kicked: bool, target: Option<Target>) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    settle(game);
}

#[test]
fn blessing_adds_lifelink_only_to_a_legendary_creature() {
    for (name, legendary) in [("Yargle, Glutton of Urborg", true), ("Hill Giant", false)] {
        let player = Player::P0;
        let mut game = scenario(player);
        let target = put(&mut game, player.other(), name, Zone::Battlefield);
        let before = stats(&game, target);
        let spell = put(&mut game, player, "Blessing of Belzenlok", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(stats(&game, target), (before.0 + 2, before.1 + 1));
        assert_eq!(
            game.keywords(target).contains(Keywords::LIFELINK),
            legendary
        );
    }
}

#[test]
fn bloodstone_goblin_observes_committed_kicker() {
    for kicked in [false, true] {
        let player = Player::P0;
        let mut game = scenario(player);
        let goblin = put(&mut game, player, "Bloodstone Goblin", Zone::Battlefield);
        let confessor = put(&mut game, player, "Stronghold Confessor", Zone::Hand);
        cast_kicker(&mut game, confessor, kicked, None);
        let amount = i128::from(kicked);
        assert_eq!(stats(&game, goblin), (2 + amount, 2 + amount));
        assert_eq!(game.keywords(goblin).contains(Keywords::MENACE), kicked);
    }
}

#[test]
fn vanilla_body_and_printed_haste_are_distinct() {
    let player = Player::P0;
    let mut game = scenario(player);
    let evangel = put(&mut game, player, "Cabal Evangel", Zone::Hand);
    let pilgrim = put(&mut game, player, "Pyromantic Pilgrim", Zone::Hand);
    for card in [evangel, pilgrim] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(stats(&game, evangel), (2, 2));
    assert_eq!(stats(&game, pilgrim), (3, 1));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::Attack { card: evangel });
    act(&mut game, Action::Attack { card: pilgrim });
}

fn activate_and_resolve(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    settle(game);
}

#[test]
fn shade_and_sentinel_keep_their_effects_on_the_exact_source() {
    let player = Player::P0;
    let mut game = scenario(player);
    let shade = put(&mut game, player, "Dread Shade", Zone::Battlefield);
    let sentinel = put(&mut game, player, "Drudge Sentinel", Zone::Battlefield);
    for _ in 0..2 {
        activate_and_resolve(&mut game, shade);
    }
    assert_eq!(stats(&game, shade), (5, 5));
    assert_eq!(stats(&game, sentinel), (2, 1));
    activate_and_resolve(&mut game, sentinel);
    assert!(game.object_view(sentinel).tapped);
    activate_and_resolve(&mut game, sentinel);
    assert!(game.keywords(sentinel).contains(Keywords::INDESTRUCTIBLE));
    game.move_object(sentinel, Zone::Exile);
    game.move_object(sentinel, Zone::Battlefield);
    assert!(!game.keywords(sentinel).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn eviscerate_destroys_a_creature_that_is_not_indestructible() {
    for (name, destination) in [
        ("Bear Cub", Zone::Graveyard),
        ("Darksteel Colossus", Zone::Battlefield),
    ] {
        let player = Player::P0;
        let mut game = scenario(player);
        let target = put(&mut game, player.other(), name, Zone::Battlefield);
        let spell = put(&mut game, player, "Eviscerate", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, destination);
    }
}

#[test]
fn fervent_strike_grants_both_keywords_to_a_legal_opposing_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Fervent Strike", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(stats(&game, target), (3, 2));
    assert!(
        game.keywords(target)
            .contains(Keywords::HASTE.union(Keywords::FIRST_STRIKE))
    );
}

#[test]
fn fungal_infection_uses_one_legal_target_and_creates_the_saproling() {
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(
        &mut game,
        player.other(),
        "Battlefield Raptor",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Fungal Infection", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut fizzle = game.clone();
    fizzle.move_object(target, Zone::Exile);
    settle(&mut fizzle);
    assert_eq!(fizzle.controlled_token_ids(player).count(), 0);
    settle(&mut game);
    assert_eq!(stats(&game, target), (0, 1));
    let token = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(stats(&game, token), (1, 1));
    assert!(game.has_subtype(token, "Saproling"));
}

#[test]
fn rampaging_cyclops_counts_only_its_current_exact_blockers() {
    let player = Player::P1;
    let mut game = scenario(player);
    let cyclops = put(&mut game, player, "Rampaging Cyclops", Zone::Battlefield);
    let blockers = [
        put(&mut game, player.other(), "Bear Cub", Zone::Battlefield),
        put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        ),
    ];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: cyclops });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for blocker in blockers {
        act(
            &mut game,
            Action::Block {
                attacker: cyclops,
                blocker,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(stats(&game, cyclops), (2, 4));
    game.move_object(blockers[0], Zone::Exile);
    game.move_object(blockers[0], Zone::Battlefield);
    assert_eq!(stats(&game, cyclops), (4, 4));
}

#[test]
fn shivan_fire_deals_only_the_paid_kicker_damage() {
    for (kicked, amount) in [(false, 2), (true, 4)] {
        let player = Player::P0;
        let mut game = scenario(player);
        let target = put(
            &mut game,
            player.other(),
            "Nyxborn Colossus",
            Zone::Battlefield,
        );
        let spell = put(&mut game, player, "Shivan Fire", Zone::Hand);
        cast_kicker(&mut game, spell, kicked, Some(Target::Card(target)));
        assert_eq!(game.state.objects[target as usize].damage, amount);
    }
}

#[test]
fn skirk_prospector_can_pay_with_another_goblin_then_itself() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let skirk = put(&mut game, player, "Skirk Prospector", Zone::Hand);
    let fodder = put(&mut game, player, "Goblin Instigator", Zone::Battlefield);
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana[3] = 1;
    cast(&mut game, skirk, None);
    settle(&mut game);
    assert!(game.state.objects[skirk as usize].summoning_sick);
    for sacrificed in [fodder, skirk] {
        act(
            &mut game,
            Action::AnnounceMana {
                card: skirk,
                ability: 0,
                counter_payment: Counters::default(),
                production: [0, 0, 0, 1, 0, 0],
            },
        );
        let object = game.object_ref(other);
        reject(&mut game, Action::ChooseAdditionalCost { object });
        let object = game.object_ref(sacrificed);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.object_view(sacrificed).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.players[player.index()].mana[3], 2);
}

#[test]
fn skizzik_sacrifices_only_its_unkicked_incarnation() {
    for kicked in [true, false] {
        let player = Player::P0;
        let mut game = scenario(player);
        let skizzik = put(&mut game, player, "Skizzik", Zone::Hand);
        cast_kicker(&mut game, skizzik, kicked, None);
        assert!(
            game.keywords(skizzik)
                .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
        );
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(
            game.object_view(skizzik).zone,
            if kicked {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn stronghold_confessor_enters_with_only_its_paid_counters() {
    for (kicked, counters) in [(true, 2), (false, 0)] {
        let player = Player::P0;
        let mut game = scenario(player);
        let card = put(&mut game, player, "Stronghold Confessor", Zone::Hand);
        cast_kicker(&mut game, card, kicked, None);
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), counters);
        assert!(game.keywords(card).contains(Keywords::MENACE));
    }
}

#[test]
fn two_headed_giant_distinguishes_each_face_pair() {
    for heads in 0..=2 {
        let player = Player::P0;
        let mut game = scenario(player);
        let giant = put(&mut game, player, "Two-Headed Giant", Zone::Battlefield);
        let seed = (0..100)
            .find(|&seed| {
                let mut rng = rustmage_core::rng::Rng(seed);
                rng.below(2) + rng.below(2) == heads
            })
            .unwrap();
        game.state.rng = rustmage_core::rng::Rng(seed);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: giant });
        act(&mut game, Action::FinishAttackers);
        settle(&mut game);
        assert_eq!(
            game.keywords(giant).contains(Keywords::DOUBLE_STRIKE),
            heads == 2
        );
        assert_eq!(game.keywords(giant).contains(Keywords::MENACE), heads == 0);
    }
}

#[test]
fn windgrace_acolyte_mills_then_gains_life_even_with_a_short_library() {
    let player = Player::P0;
    let mut game = scenario(player);
    while game.state.players[player.index()].library.len() > 2 {
        let object = *game.state.players[player.index()].library.last().unwrap();
        game.move_object(object, Zone::Exile);
    }
    let milled = game.state.players[player.index()].library.clone();
    let acolyte = put(&mut game, player, "Windgrace Acolyte", Zone::Hand);
    cast(&mut game, acolyte, None);
    settle(&mut game);
    assert!(game.keywords(acolyte).contains(Keywords::FLYING));
    assert_eq!(game.state.players[player.index()].life, 23);
    assert!(
        milled
            .iter()
            .all(|&id| game.object_view(id).zone == Zone::Graveyard)
    );
}
