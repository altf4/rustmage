//! Red card rules, including the live Party and land-entry routes.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn reach(game: &mut Game, pending: Pending) {
    for _ in 0..24 {
        if game.state.pending == pending {
            return;
        }
        assert_eq!(game.state.pending, Pending::Priority);
        act(game, Action::Pass);
    }
    panic!("did not reach {pending:?}");
}

fn additional(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn add_roles(game: &mut Game, p: Player) -> [CardId; 4] {
    [
        "Marauding Blight-Priest",
        "Grotag Night-Runner",
        "Expedition Champion",
        "Fissure Wizard",
    ]
    .map(|name| put(game, p, name, Zone::Battlefield))
}

#[test]
fn expedition_champion_requires_another_controlled_warrior() {
    let p = Player::P0;
    let mut game = scenario(p);
    let champion = put(&mut game, p, "Expedition Champion", Zone::Battlefield);
    put(
        &mut game,
        p.other(),
        "Expedition Champion",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, champion), (2, 3));
    let warrior = put(&mut game, p, "Grotag Bug-Catcher", Zone::Battlefield);
    assert_eq!(stats(&game, champion), (4, 3));
    let second = put(&mut game, p, "Sneaking Guide", Zone::Battlefield);
    assert_eq!(stats(&game, champion), (4, 3));
    game.move_object(warrior, Zone::Graveyard);
    assert_eq!(stats(&game, champion), (2, 3));
    assert!(game.on_battlefield(second));
}

#[test]
fn fissure_wizard_can_decline_or_draw_after_discarding_one_private_card() {
    let p = Player::P1;
    let mut game = scenario(p);
    let wizard = put(&mut game, p, "Fissure Wizard", Zone::Hand);
    let land = put(&mut game, p, "Island", Zone::Hand);
    let enemy = put(&mut game, p.other(), "Opt", Zone::Hand);
    cast(&mut game, wizard, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, wizard), (2, 1));
    pass_pair(&mut game);
    let choice = game.observe(p).effect_choice.unwrap();
    assert!(choice.optional);
    assert_eq!(choice.amount, 1);
    assert!(game.observe(p.other()).effect_choice.is_none());
    reject(&mut game, Action::Discard { card: enemy });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(land).zone, Zone::Hand);
    assert_eq!(
        decline.observe(p).players[p.index()].cards_drawn_this_turn,
        0
    );

    act(&mut game, Action::Discard { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn grotag_bug_catcher_samples_the_party_when_the_attack_trigger_resolves() {
    let p = Player::P0;
    let mut game = scenario(p);
    let goblin = put(&mut game, p, "Grotag Bug-Catcher", Zone::Battlefield);
    let rogue = put(&mut game, p, "Grotag Night-Runner", Zone::Battlefield);
    put(&mut game, p, "Marauding Blight-Priest", Zone::Battlefield);
    assert!(game.keywords(goblin).contains(Keywords::TRAMPLE));
    reach(&mut game, Pending::Attackers);
    act(&mut game, Action::Attack { card: goblin });
    act(&mut game, Action::FinishAttackers);
    game.move_object(rogue, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(stats(&game, goblin), (3, 2));
}

#[test]
fn grotag_night_runner_grants_ordinary_land_play_after_combat_damage() {
    let p = Player::P0;
    let mut game = scenario(p);
    let rogue = put(&mut game, p, "Grotag Night-Runner", Zone::Battlefield);
    let land = *game.state.players[p.index()].library.last().unwrap();
    let hit = DamageEvent {
        source: game.damage_source(rogue),
        target: Target::Player(p.other()),
        amount: 2,
        combat: true,
        preventable: true,
    };
    let mut noncombat = game.clone();
    noncombat.apply_damage_batch(&[DamageEvent {
        combat: false,
        ..hit
    }]);
    noncombat.prepare_triggers();
    assert!(noncombat.state.stack.is_empty());

    game.apply_damage_batch(&[hit]);
    game.prepare_triggers();
    game.move_object(rogue, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn inordinate_rage_grows_then_scries_only_with_a_surviving_target() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Inordinate Rage", Zone::Hand);
    let creature = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = *game.state.players[p.index()].library.last().unwrap();
    cast(&mut game, spell, Some(Target::Card(creature)));
    let mut gone = game.clone();
    gone.move_object(creature, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.state.players[p.index()].library.last(), Some(&land));

    pass_pair(&mut game);
    assert_eq!(stats(&game, creature), (5, 4));
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: land,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[p.index()].library.first(), Some(&land));
}

#[test]
fn molten_blast_and_thundering_rebuke_apply_their_typed_targets_and_damage() {
    let p = Player::P0;
    for (name, mode, dealt) in [
        ("Molten Blast", Some(0), 2),
        ("Molten Blast", Some(1), 0),
        ("Thundering Rebuke", None, 4),
    ] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, name, Zone::Hand);
        let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
        game.add_counter(creature, CounterKind::PlusOne, 4);
        act(&mut game, Action::AnnounceCast { card: spell });
        if let Some(mode) = mode {
            act(&mut game, Action::ChooseMode { mode });
        }
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        if mode == Some(1) {
            reject(&mut game, target(creature));
            act(&mut game, target(artifact));
        } else {
            reject(&mut game, target(artifact));
            act(&mut game, target(creature));
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(creature).damage, dealt);
        assert_eq!(game.on_battlefield(artifact), mode != Some(1));
    }
}

#[test]
fn roil_eruption_and_scorch_rider_observe_the_exact_kicker_payment() {
    let p = Player::P1;
    for kicked in [false, true] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Roil Eruption", Zone::Hand);
        game.state.players[p.index()].mana = [0, 0, 0, 1, 0, if kicked { 6 } else { 1 }];
        act(&mut game, Action::AnnounceCast { card: spell });
        if !kicked {
            reject(&mut game, Action::ChooseKicker { pay: true });
        }
        act(&mut game, Action::ChooseKicker { pay: kicked });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(
            game.observe(p).players[p.other().index()].life,
            STARTING_LIFE - if kicked { 5 } else { 3 }
        );

        game.state.players[p.index()].mana = [
            0,
            0,
            0,
            if kicked { 2 } else { 1 },
            0,
            if kicked { 4 } else { 3 },
        ];
        let rider = put(&mut game, p, "Scorch Rider", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: rider });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, rider), (4, 3));
        assert_eq!(game.keywords(rider).contains(Keywords::HASTE), kicked);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn scavenged_blade_attaches_on_entry_and_equip_moves_the_bonus() {
    let p = Player::P0;
    let mut game = scenario(p);
    let blade = put(&mut game, p, "Scavenged Blade", Zone::Hand);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, blade, None);
    pass_pair(&mut game);
    reject(&mut game, target(enemy));
    act(&mut game, target(first));
    settle(&mut game);
    assert_eq!(stats(&game, first), (4, 2));
    assert_eq!(stats(&game, second), (2, 2));
    act(&mut game, activate(blade));
    act(&mut game, target(second));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, first), (2, 2));
    assert_eq!(stats(&game, second), (4, 2));
}

#[test]
fn shatterskull_minotaur_reduces_only_generic_cost_by_the_party() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Shatterskull Minotaur", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    let cast_spell = Action::AnnounceCast { card: spell };
    reject(&mut game, cast_spell.clone());
    add_roles(&mut game, p);
    let mut wrong_color = game.clone();
    wrong_color.state.players[p.index()].mana = [0, 0, 0, 1, 0, 5];
    reject(&mut wrong_color, cast_spell.clone());
    act(&mut game, cast_spell);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&game, spell), (5, 4));
    assert!(game.keywords(spell).contains(Keywords::HASTE));
}

#[test]
fn skyclave_geopede_stacks_its_controller_land_triggers() {
    let p = Player::P1;
    let mut game = scenario(p);
    let insect = put(&mut game, p, "Skyclave Geopede", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Forest", Zone::Hand);
    game.move_object(enemy, Zone::Battlefield);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    let player = &mut game.state.players[p.index()];
    player.extra_land_plays_granted = 1;
    player.extra_land_plays_remaining = 1;
    for (power, toughness) in [(5, 3), (7, 5)] {
        let land = put(&mut game, p, "Forest", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        settle(&mut game);
        assert_eq!(stats(&game, insect), (power, toughness));
    }
    assert!(game.keywords(insect).contains(Keywords::TRAMPLE));
}

#[test]
fn sneaking_guide_uses_live_power_and_can_help_an_opponents_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let guide = put(&mut game, p, "Sneaking Guide", Zone::Battlefield);
    let weak = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let strong = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let mut sick = game.clone();
    sick.state.objects[guide as usize].summoning_sick = true;
    reject(&mut sick, activate(guide));
    act(&mut game, activate(guide));
    reject(&mut game, target(strong));
    act(&mut game, target(weak));
    pay(&mut game);
    let mut changed = game.clone();
    changed.add_counter(weak, CounterKind::PlusOne, 1);
    settle(&mut changed);
    assert!(!changed.keywords(weak).contains(Keywords::CANT_BE_BLOCKED));
    settle(&mut game);
    assert!(game.keywords(weak).contains(Keywords::CANT_BE_BLOCKED));
    assert!(game.object_view(guide).tapped);
}

#[test]
fn synchronized_spellcraft_and_thundering_sparkmage_count_the_live_party() {
    let p = Player::P1;
    for is_spell in [false, true] {
        let mut game = scenario(p);
        let roles = add_roles(&mut game, p);
        let target_card = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        game.add_counter(target_card, CounterKind::PlusOne, 6);
        if is_spell {
            let craft = put(&mut game, p, "Synchronized Spellcraft", Zone::Hand);
            cast(&mut game, craft, Some(Target::Card(target_card)));
        } else {
            let mage = put(&mut game, p, "Thundering Sparkmage", Zone::Hand);
            cast(&mut game, mage, None);
            pass_pair(&mut game);
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            act(&mut game, target(target_card));
        }
        game.move_object(roles[0], Zone::Graveyard);
        settle(&mut game);
        assert_eq!(
            game.object_view(target_card).damage,
            if is_spell { 4 } else { 3 }
        );
        assert_eq!(
            game.observe(p).players[p.other().index()].life,
            STARTING_LIFE - if is_spell { 3 } else { 0 }
        );
    }
}

#[test]
fn teeterpeak_ambusher_can_pump_twice_without_tapping() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Teeterpeak Ambusher", Zone::Battlefield);
    game.state.objects[source as usize].summoning_sick = true;
    game.state.players[p.index()].mana = [0, 0, 0, 2, 0, 4];
    for power in [3, 5] {
        act(&mut game, activate(source));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, source), (power, 3));
        assert!(!game.object_view(source).tapped);
    }
    reject(&mut game, activate(source));
}

#[test]
fn tormenting_voice_pays_with_another_card_and_draws_exactly_two() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Tormenting Voice", Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let land = put(&mut game, p, "Island", Zone::Hand);
    act(&mut game, announce);
    let self_cost = additional(&game, spell);
    reject(&mut game, self_cost);
    let discard = additional(&game, land);
    act(&mut game, discard);
    pay(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn tuktuk_rubblefort_supplies_haste_without_losing_defender_or_reach() {
    let p = Player::P0;
    let mut game = scenario(p);
    let wall = put(&mut game, p, "Tuktuk Rubblefort", Zone::Battlefield);
    let fresh = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[fresh as usize].summoning_sick = true;
    assert_eq!(stats(&game, wall), (0, 3));
    assert!(
        game.keywords(wall)
            .contains(Keywords::DEFENDER.union(Keywords::REACH))
    );
    assert!(!game.keywords(opponent).contains(Keywords::HASTE));
    reach(&mut game, Pending::Attackers);
    reject(&mut game, Action::Attack { card: wall });
    let mut gone = game.clone();
    gone.move_object(wall, Zone::Exile);
    reject(&mut gone, Action::Attack { card: fresh });
    act(&mut game, Action::Attack { card: fresh });
    assert!(game.keywords(fresh).contains(Keywords::HASTE));
}
