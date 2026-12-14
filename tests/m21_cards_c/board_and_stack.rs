use super::{activate, pass_pair};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn attack(game: &mut Game, creature: CardId) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    act(game, Action::Attack { card: creature });
    act(game, Action::FinishAttackers);
}

#[test]
fn the_dilophosaur_rechecks_ferocious_after_attack_and_keeps_deathtouch() {
    let player = Player::P0;
    for remove_enabler in [false, true] {
        let mut game = scenario(player);
        let dinosaur = put(&mut game, player, "Ornery Dilophosaur", Zone::Battlefield);
        let enabler = put(&mut game, player, "Serra Angel", Zone::Battlefield);
        attack(&mut game, dinosaur);
        assert!(
            game.object_view(dinosaur)
                .keywords
                .contains(Keywords::DEATHTOUCH)
        );
        assert_eq!(game.state.stack.len(), 1);
        if remove_enabler {
            game.move_object(enabler, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(
            stats(&game, dinosaur),
            if remove_enabler { (2, 2) } else { (4, 4) }
        );
    }
}

#[test]
fn predatory_wurm_tracks_control_of_an_actual_garruk_and_attacks_untapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wurm = put(&mut game, player, "Predatory Wurm", Zone::Battlefield);
    put(&mut game, player, "Garruk's Uprising", Zone::Battlefield);
    let garruk = put(
        &mut game,
        player.other(),
        "Garruk, Veiled Butcher",
        Zone::Battlefield,
    );
    game.add_counter(garruk, CounterKind::Loyalty, 3);
    assert_eq!(stats(&game, wurm), (4, 4));
    game.change_controller(game.object_ref(garruk), player);
    assert_eq!(stats(&game, wurm), (6, 6));
    attack(&mut game, wurm);
    assert!(!game.object_view(wurm).tapped);
    game.move_object(garruk, Zone::Exile);
    assert_eq!(stats(&game, wurm), (4, 4));
}

#[test]
fn pridemalkin_targets_an_own_creature_and_grants_trample_only_to_own_plus_one_bearers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.add_counter(opposing, CounterKind::PlusOne, 1);
    let cat = put(&mut game, player, "Pridemalkin", Zone::Hand);
    cast(&mut game, cat, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    target(&mut game, own);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).counters.plus_one, 1);
    assert!(game.object_view(own).keywords.contains(Keywords::TRAMPLE));
    assert!(
        !game
            .object_view(opposing)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    game.change_controller(game.object_ref(opposing), player);
    assert!(
        game.object_view(opposing)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    game.remove_all_counters(own);
    assert!(!game.object_view(own).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn quirion_dryad_counts_a_qualifying_multicolor_spell_once_and_skips_pure_green() {
    let player = Player::P0;
    let mut game = scenario(player);
    let dryad = put(&mut game, player, "Quirion Dryad", Zone::Battlefield);
    let green = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let mixed = put(&mut game, player, "Lightning Helix", Zone::Hand);
    cast(&mut game, green, None);
    settle(&mut game);
    assert_eq!(game.object_view(dryad).counters.plus_one, 0);
    cast(&mut game, mixed, Some(Target::Player(player.other())));
    settle(&mut game);
    assert_eq!(game.object_view(dryad).counters.plus_one, 1);
}

#[test]
fn rambunctious_mutt_destroys_an_opposing_artifact_or_enchantment() {
    let player = Player::P0;
    for name in ["Goldvein Pick", "Leyline of Hope"] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
        let invalid = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let enemy = put(&mut game, player.other(), name, Zone::Battlefield);
        let mutt = put(&mut game, player, "Rambunctious Mutt", Zone::Hand);
        cast(&mut game, mutt, None);
        pass_pair(&mut game);
        for rejected in [own, invalid] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(rejected),
                },
            );
        }
        target(&mut game, enemy);
        finish_targets(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    }
}

#[test]
fn read_the_tides_allows_zero_creatures_and_bounces_the_remaining_legal_target() {
    let player = Player::P0;
    for (mode, targets) in [(0, false), (1, false), (1, true)] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.change_controller(game.object_ref(enemy), player);
        let spell = put(&mut game, player, "Read the Tides", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        if targets {
            target(&mut game, own);
            target(&mut game, enemy);
        }
        finish_targets(&mut game);
        pay(&mut game);
        if targets {
            game.move_object(own, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            if mode == 0 { 3 } else { 0 }
        );
        if targets {
            let returned = game.object_view(enemy);
            assert_eq!(
                (returned.zone, returned.owner),
                (Zone::Hand, player.other())
            );
        } else {
            assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn rewind_counters_and_then_untaps_lands_from_both_sides() {
    let active = Player::P0;
    let player = active.other();
    let mut game = scenario(active);
    let own = put(&mut game, player, "Island", Zone::Battlefield);
    let enemy = put(&mut game, active, "Plains", Zone::Battlefield);
    let creature = put(&mut game, active, "Grizzly Bears", Zone::Hand);
    let rewind = put(&mut game, player, "Rewind", Zone::Hand);
    game.state.objects[own as usize].tapped = true;
    game.state.objects[enemy as usize].tapped = true;
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    cast(&mut game, rewind, Some(Target::Spell(creature)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    for card in [own, enemy] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectLand { object });
    }
    act(&mut game, Action::FinishLandSelection);
    settle(&mut game);
    assert!(!game.object_view(own).tapped);
    assert!(!game.object_view(enemy).tapped);
}

#[test]
fn riddleform_animation_is_optional_and_scry_is_an_independent_paid_ability() {
    let player = Player::P0;
    for accept in [false, true] {
        let mut game = scenario(player);
        let form = put(&mut game, player, "Riddleform", Zone::Battlefield);
        let draw = put(&mut game, player, "Quick Study", Zone::Hand);
        cast(&mut game, draw, None);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept });
        settle(&mut game);
        let result = game.object_view(form);
        assert_eq!(result.is_creature(), accept);
        assert_ne!(result.kinds & 32, 0);
        if accept {
            assert_eq!((result.power, result.toughness), (3, 3));
            assert!(result.has_subtype("Sphinx"));
            assert!(result.keywords.contains(Keywords::FLYING));
        }
        let top = put(&mut game, player, "Island", Zone::Library);
        activate(&mut game, form, 0, None);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        assert_eq!(game.state.players[player.index()].library[0], top);
    }
}

#[test]
fn roaming_ghostlight_bounces_a_non_spirit_but_cannot_choose_itself() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let ghost = put(&mut game, player, "Roaming Ghostlight", Zone::Hand);
    cast(&mut game, ghost, None);
    pass_pair(&mut game);
    assert!(game.object_view(ghost).keywords.contains(Keywords::FLYING));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ghost),
        },
    );
    target(&mut game, creature);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
}

#[test]
fn rookie_mistake_distinguishes_both_required_targets_after_one_becomes_illegal() {
    let player = Player::P0;
    for remove_first in [false, true] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let spell = put(&mut game, player, "Rookie Mistake", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        target(&mut game, own);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        target(&mut game, enemy);
        finish_targets(&mut game);
        pay(&mut game);
        if remove_first {
            game.move_object(own, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(stats(&game, enemy), (0, 2));
        if !remove_first {
            assert_eq!(stats(&game, own), (2, 4));
        }
    }
}

#[test]
fn rousing_read_loots_for_its_controller_while_enchanting_an_opposing_creature() {
    let player = Player::P0;
    for exile_target in [false, true] {
        let mut game = scenario(player);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let aura = put(&mut game, player, "Rousing Read", Zone::Hand);
        let discard = put(&mut game, player, "Forest", Zone::Library);
        cast(&mut game, aura, Some(Target::Card(enemy)));
        if exile_target {
            game.move_object(enemy, Zone::Exile);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
            continue;
        }
        pass_pair(&mut game);
        assert_eq!(stats(&game, enemy), (3, 3));
        assert!(game.object_view(enemy).keywords.contains(Keywords::FLYING));
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
        assert_eq!(
            game.state.players[player.other().index()].cards_drawn_this_turn,
            0
        );
        act(&mut game, Action::Discard { card: discard });
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    }
}

#[test]
fn sabertooth_mauler_uses_turn_death_history_and_untaps_once() {
    let player = Player::P0;
    for death in [false, true] {
        let mut game = scenario(player);
        let victim = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.move_object(victim, if death { Zone::Graveyard } else { Zone::Exile });
        let mauler = put(&mut game, player, "Sabertooth Mauler", Zone::Battlefield);
        game.state.objects[mauler as usize].tapped = true;
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(mauler).counters.plus_one, u64::from(death));
        assert_eq!(game.object_view(mauler).tapped, !death);
    }
}

#[test]
fn sigiled_contender_has_lifelink_only_with_a_plus_one_counter() {
    let player = Player::P0;
    for plus_one in [false, true] {
        let mut game = scenario(player);
        let contender = put(&mut game, player, "Sigiled Contender", Zone::Battlefield);
        let counter = if plus_one {
            CounterKind::PlusOne
        } else {
            CounterKind::Oil
        };
        game.add_counter(contender, counter, 1);
        assert_eq!(
            game.object_view(contender)
                .keywords
                .contains(Keywords::LIFELINK),
            plus_one
        );
        attack(&mut game, contender);
        pass_pair(&mut game);
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            if plus_one { 24 } else { 20 }
        );
        assert_eq!(
            game.state.players[player.other().index()].life,
            if plus_one { 16 } else { 17 }
        );
    }
}

#[test]
fn silversmote_ghoul_returns_tapped_at_three_life_and_can_still_be_sacrificed() {
    let player = Player::P0;
    for amount in [2, 3] {
        let mut game = scenario(player);
        let ghoul = put(&mut game, player, "Silversmote Ghoul", Zone::Graveyard);
        if amount == 2 {
            let land = put(&mut game, player, "Radiant Fountain", Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
        } else {
            let life = put(&mut game, player, "Revitalize", Zone::Hand);
            cast(&mut game, life, None);
        }
        settle(&mut game);
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        if amount == 2 {
            assert_eq!(game.object_view(ghoul).zone, Zone::Graveyard);
        } else {
            assert_eq!(game.object_view(ghoul).zone, Zone::Battlefield);
            assert!(game.object_view(ghoul).tapped);
            let before = game.state.players[player.index()].library.len();
            activate(&mut game, ghoul, 0, None);
            assert_eq!(game.object_view(ghoul).zone, Zone::Graveyard);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].library.len(), before - 1);
        }
    }
}
