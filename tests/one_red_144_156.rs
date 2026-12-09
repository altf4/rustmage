//! Final red Phyrexia scenarios, including Jumpstart and a reprint.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, counter_payment: Counters) {
    choose(game, |action| {
        matches!(action,
        Action::Activate { card: source, ability: 0, counter_payment: payment, .. }
        | Action::AnnounceActivate { card: source, ability: 0, counter_payment: payment }
        if *source == card && *payment == counter_payment)
    });
}

#[test]
fn rebel_salvo_affinity_preserves_red_and_removes_indestructible_before_sba() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, player, "Barbed Batterfist", Zone::Battlefield);
    let creature = put(
        &mut game,
        player.other(),
        "Resistance Skywarden",
        Zone::Battlefield,
    );
    let salvo = put(&mut game, player, "Rebel Salvo", Zone::Hand);
    game.add_counter(creature, CounterKind::Indestructible, 1);
    assert!(
        game.keywords(creature).contains(
            Keywords::INDESTRUCTIBLE
                .union(Keywords::REACH)
                .union(Keywords::MENACE)
        )
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: salvo });
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, salvo, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn red_sun_twilight_delays_the_exact_created_copy_exile() {
    let player = Player::P1;
    let mut game = scenario(player);
    let artifact = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let indestructible = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    game.add_counter(indestructible, CounterKind::Indestructible, 1);
    let spell = put(&mut game, player, "Red Sun's Twilight", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 5 });
    for card in [artifact, indestructible] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    let created: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(created.len(), 1);
    let copy = created[0];
    assert_eq!(game.object_view(copy).card, game.object_view(artifact).card);
    assert!(game.keywords(copy).contains(Keywords::HASTE));
    assert!(game.on_battlefield(indestructible));
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(!game.on_battlefield(copy));
}

#[test]
fn sawblade_and_flamestoker_track_noncreature_casts_and_thrill_pays_its_discard() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let stoker = put(
        &mut game,
        player,
        "Vindictive Flamestoker",
        Zone::Battlefield,
    );
    let scamp = put(&mut game, player, "Sawblade Scamp", Zone::Battlefield);
    let thrill = put(&mut game, player, "Thrill of Possibility", Zone::Hand);
    let discarded = put(&mut game, player, "Mountain", Zone::Hand);
    let refill: Vec<_> = game.state.players[player.index()]
        .library
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    game.state.objects[scamp as usize].summoning_sick = true;
    act(&mut game, Action::AnnounceCast { card: thrill });
    let object = game.object_ref(discarded);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.hand_count(player), 2);
    assert_eq!(game.counter_count(stoker, CounterKind::Oil), 1);
    assert_eq!(game.counter_count(scamp, CounterKind::Oil), 1);
    activate(&mut game, scamp, Counters::of(CounterKind::Oil, 1));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert!(game.object_view(scamp).tapped);
    assert_eq!(game.counter_count(scamp, CounterKind::Oil), 0);

    game.add_counter(stoker, CounterKind::Oil, 5);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    activate(&mut game, stoker, Counters::default());
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(stoker).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(
        game.state.pending,
        Pending::EffectDiscard {
            player,
            remaining: 2,
        }
    );
    for &card in &refill {
        act(&mut game, Action::Discard { card });
    }
    for card in refill {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    settle(&mut game);
    assert_eq!(game.hand_count(player), 4);
}

#[test]
fn shrapnel_slinger_can_sacrifice_itself_before_it_selects_its_target() {
    let player = Player::P1;
    let mut game = scenario(player);
    let slinger = put(&mut game, player, "Shrapnel Slinger", Zone::Hand);
    let artifact = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let own = put(&mut game, player, "Short Bow", Zone::Battlefield);
    cast(&mut game, slinger, None);
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    let object = game.object_ref(slinger);
    act(&mut game, Action::ChooseAdditionalCost { object });
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    assert_eq!(game.object_view(slinger).zone, Zone::Graveyard);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
}

#[test]
fn slobad_uses_the_paid_artifact_mana_value_and_restricts_the_mana() {
    let player = Player::P0;
    let mut game = scenario(player);
    let slobad = put(&mut game, player, "Slobad, Iron Goblin", Zone::Battlefield);
    let fuel = put(&mut game, player, "Meteor Golem", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Meteor Golem", Zone::Battlefield);
    let artifact = put(&mut game, player, "Hedron Archive", Zone::Hand);
    let nonartifact = put(&mut game, player, "Hill Giant", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::AnnounceMana {
            card: slobad,
            ability: 0,
            production: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    let object = game.object_ref(foreign);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(fuel);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 7, 0, 0]);
    assert_eq!(
        game.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation
    );
    assert_eq!(game.object_view(fuel).zone, Zone::Graveyard);
    assert!(game.object_view(slobad).tapped);
    assert!(game.state.stack.is_empty());
    assert!(!game.legal_actions().iter().any(|action| matches!(action,
        Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == nonartifact)));
    cast(&mut game, artifact, None);
    settle(&mut game);
    assert!(game.on_battlefield(artifact));
}

#[test]
fn forge_horror_size_and_cleanup_and_rhuk_equipment_have_exact_recipients() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let forge = put(&mut game, player, "Urabrask's Forge", Zone::Battlefield);
    let rhuk = put(&mut game, player, "Rhuk, Hexgold Nabber", Zone::Battlefield);
    let splitter = put(&mut game, player, "Vulshok Splitter", Zone::Hand);
    cast(&mut game, splitter, None);
    settle(&mut game);
    let rebel = game.controlled_token_ids(player).next().unwrap();
    let enemy_gear = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(enemy_gear), game.object_ref(rebel)));
    assert!(
        game.keywords(rhuk)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    game.move_object(rebel, Zone::Graveyard);
    game.prepare_triggers();
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    for attachment in [splitter, enemy_gear] {
        assert_eq!(
            game.object_view(attachment).attached_to,
            Some(game.object_ref(rhuk))
        );
    }
    game.move_object(enemy_gear, Zone::Graveyard);
    assert_eq!(stats(&game, rhuk), (4, 2));
    game.add_counter(forge, CounterKind::Oil, 2);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    settle(&mut game);
    let horror = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.counter_count(forge, CounterKind::Oil), 3);
    assert_eq!(stats(&game, horror), (3, 1));
    assert!(
        game.keywords(horror)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    game.move_object(forge, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(!game.on_battlefield(horror));
    assert!(game.on_battlefield(rhuk));
}

#[test]
fn anointer_counts_oiled_permanents_then_volt_charge_can_add_oil() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let anointer = put(&mut game, player, "Urabrask's Anointer", Zone::Hand);
    let volt = put(&mut game, player, "Volt Charge", Zone::Hand);
    let first = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    for (card, count) in [(first, 4), (second, 1), (foreign, 3)] {
        game.add_counter(card, CounterKind::Oil, count);
    }
    cast(&mut game, anointer, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    cast(&mut game, volt, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    let object = game.object_ref(first);
    act(&mut game, Action::ProliferatePermanent { object });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].life, 15);
    assert_eq!(game.counter_count(first, CounterKind::Oil), 5);
    assert_eq!(game.counter_count(second, CounterKind::Oil), 1);
}
