use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::{pass_pair, pay_activation};
use crate::flows::{advance, apply_raw_and_index, attack};
const Q: Player = Player::P1;

#[test]
fn private_hand_inspection_precedes_the_draw() {
    for name in ["Peek", "Sorcerous Sight"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let secret = put(&mut g, Q, "Island", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        if name == "Sorcerous Sight" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(P),
                },
            );
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        pay(&mut g);
        pass_pair(&mut g);
        let choice = g.observe(P).hand_choice.unwrap();
        assert_eq!(choice.kind, HandChoiceKind::LookOnly);
        assert_eq!(choice.inspected_cards.unwrap()[0].id, secret);
        assert!(g.observe(Q).hand_choice.is_none());
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        apply_raw_and_index(&mut g, Action::ChooseHandCard { object: None });
        settle(&mut g);
        assert_eq!(g.object_view(secret).zone, Zone::Hand);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    }
}

#[test]
fn landcycling_is_an_alternative_to_countering_a_spell() {
    for (name, cost) in [
        ("Dismissive Denial", [0, 0, 0, 0, 0, 2]),
        ("Traumatic Visions", [0, 1, 0, 0, 0, 1]),
    ] {
        let mut g = scenario(Q);
        let spell = put(&mut g, Q, "Grizzly Bears", Zone::Hand);
        let answer = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        cast(&mut g, answer, Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let land = put(&mut g, P, "Plains", Zone::Library);
        let nonbasic = put(&mut g, P, "Evolving Wilds", Zone::Library);
        pay_activation(&mut g, card, 0, cost, None);
        pass_pair(&mut g);
        reject(&mut g, Action::ChooseSearch { card: nonbasic });
        act(&mut g, Action::ChooseSearch { card: land });
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Hand);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn mana_uses_the_current_hand_or_the_chosen_color_combination() {
    for green in [false, true] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Manamorphose", Zone::Hand);
        g.state.players[0].mana = [0, 0, 0, u32::from(!green), u32::from(green), 1];
        cast(&mut g, card, None);
        pass_pair(&mut g);
        let production = if green {
            [1, 1, 0, 0, 0, 0]
        } else {
            [0, 0, 2, 0, 0, 0]
        };
        apply_raw_and_index(&mut g, Action::ChooseMana { production });
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, production);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Inner Fire", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 3];
    cast(&mut g, card, None);
    for _ in 0..3 {
        put(&mut g, P, "Island", Zone::Hand);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 3, 0, 0]);
}

#[test]
fn targeted_player_draws_or_discards_before_milling() {
    for name in ["Inspiration", "Horrifying Revelation"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let discarded = put(&mut g, Q, "Island", Zone::Hand);
        put(&mut g, Q, "Swamp", Zone::Hand);
        let top = put(&mut g, Q, "Mountain", Zone::Library);
        cast(&mut g, card, Some(Target::Player(Q)));
        pass_pair(&mut g);
        if name == "Inspiration" {
            assert_eq!(g.state.players[1].cards_drawn_this_turn, 2);
            assert_eq!(g.object_view(top).zone, Zone::Hand);
        } else {
            assert_eq!(g.object_view(top).zone, Zone::Library);
            act(&mut g, Action::Discard { card: discarded });
            settle(&mut g);
            assert_eq!(g.object_view(discarded).zone, Zone::Graveyard);
            assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        }
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    }
}

#[test]
fn damage_skips_the_exempt_creatures_on_both_sides() {
    for (name, safe, amount) in [
        ("Breath Weapon", "Shivan Dragon", 2),
        ("Fiery Cannonade", "Sailor of Means", 2),
        ("Seismic Shudder", "Shivan Dragon", 1),
        ("Tremor", "Shivan Dragon", 1),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let pairs = [P, Q].map(|p| {
            (
                put(&mut g, p, safe, Zone::Battlefield),
                put(&mut g, p, "Hill Giant", Zone::Battlefield),
            )
        });
        cast(&mut g, card, None);
        settle(&mut g);
        for (safe, hit) in pairs {
            assert_eq!(g.object_view(safe).damage, 0, "{name}");
            assert_eq!(g.object_view(hit).damage, amount, "{name}");
        }
    }
}

fn pacify(g: &mut Game, id: CardId) -> CardId {
    let aura = put(g, P, "Pacifism", Zone::Hand);
    cast(g, aura, Some(Target::Card(id)));
    settle(g);
    aura
}

#[test]
fn mass_enchantment_removal_distinguishes_auras() {
    for name in ["Tranquility", "Hush", "Tranquil Path", "Serene Heart"] {
        let mut g = scenario(P);
        let id = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let anthem = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
        let aura = pacify(&mut g, id);
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(
            g.object_view(anthem).zone,
            if name == "Serene Heart" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if name == "Tranquil Path" { 1 } else { 0 }
        );
    }
}

#[test]
fn counter_changes_precede_proliferation_or_drawing() {
    for name in [
        "Grim Affliction",
        "Spread the Sickness",
        "Instill Infection",
    ] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        g.state.players[1].poison_counters = 1;
        cast(&mut g, card, Some(Target::Card(target)));
        pass_pair(&mut g);
        if name == "Spread the Sickness" {
            assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.counter_count(target, CounterKind::MinusOne), 1);
        }
        if name == "Instill Infection" {
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        } else {
            act(&mut g, Action::ProliferatePlayer { player: Q });
            act(&mut g, Action::FinishProliferate);
            assert_eq!(g.state.players[1].poison_counters, 2);
        }
        settle(&mut g);
    }
}

#[test]
fn zone_changes_keep_track_of_enchantment_and_library_position() {
    for name in [
        "Cut the Earthly Bond",
        "Venomous Vines",
        "Isolation at Orthanc",
    ] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let top = put(&mut g, Q, "Island", Zone::Library);
        if name != "Isolation at Orthanc" {
            reject(&mut g, Action::AnnounceCast { card });
            pacify(&mut g, target);
        }
        cast(&mut g, card, Some(Target::Card(target)));
        settle(&mut g);
        match name {
            "Cut the Earthly Bond" => assert_eq!(g.object_view(target).zone, Zone::Hand),
            "Venomous Vines" => assert_eq!(g.object_view(target).zone, Zone::Graveyard),
            _ => assert!(g.state.players[1].library.ends_with(&[target, top])),
        }
    }
}

#[test]
fn optional_tapping_phasing_and_color_choices() {
    for name in ["Twiddle", "Reality Ripple", "Quickchange"] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, Some(Target::Card(target)));
        pass_pair(&mut g);
        match name {
            "Twiddle" => {
                let mut refused = g.clone();
                act(&mut refused, Action::ChooseOptional { accept: false });
                assert!(!refused.object_view(target).tapped);
                act(&mut g, Action::ChooseOptional { accept: true });
                assert!(g.object_view(target).tapped);
            }
            "Reality Ripple" => assert!(g.object_view(target).phased_out),
            _ => {
                reject(&mut g, Action::ChooseResolutionColors { colors: 0 });
                apply_raw_and_index(&mut g, Action::ChooseResolutionColors { colors: 3 });
                assert_eq!(g.object_view(target).colors, 3);
                assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
            }
        }
        settle(&mut g);
    }
}

#[test]
fn cradle_to_grave_indexes_this_turns_entries_once_for_the_menu() {
    const SPIRIT: Card = Card::from_catalogue_id(5326);
    for count in [96, 512] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Cradle to Grave", Zone::Hand);
        let spirits = game.create_token_batch_capture(Q, SPIRIT, count, false, None, true);
        act(&mut game, Action::AnnounceCast { card: spell });

        Game::take_entry_history_rows();
        Game::limit_next_legality_check(64 * game.state.objects.len());
        let choices = game.legal_actions();
        assert_eq!(Game::take_entry_history_rows(), count as usize);
        let targets: Vec<_> = choices
            .iter()
            .filter_map(|action| match action {
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            targets.len(),
            count as usize,
            "entry history for {count} creatures"
        );
        assert!(
            targets
                .iter()
                .copied()
                .eq(spirits.iter().map(|spirit| spirit.card))
        );
    }
}

#[test]
fn creature_changes_and_narrow_removal_use_live_characteristics() {
    for (name, creature) in [
        ("Cradle to Grave", "Hill Giant"),
        ("Crushing Pain", "Shivan Dragon"),
        ("Canopy Claws", "Shivan Dragon"),
        ("Eye Gouge", "Bloodrock Cyclops"),
        ("Eye Gouge", "Hill Giant"),
        ("Iron Will", "Hill Giant"),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let target = if name == "Cradle to Grave" {
            let id = put(&mut g, P, creature, Zone::Hand);
            cast(&mut g, id, None);
            settle(&mut g);
            id
        } else {
            put(&mut g, Q, creature, Zone::Battlefield)
        };
        if name == "Crushing Pain" {
            reject(&mut g, Action::AnnounceCast { card });
            let shock = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Card(target)));
            settle(&mut g);
        }
        cast(&mut g, card, Some(Target::Card(target)));
        settle(&mut g);
        match name {
            "Canopy Claws" => assert!(!g.keywords(target).contains(Keywords::FLYING)),
            "Iron Will" => assert_eq!(stats(&g, target), (3, 7)),
            "Eye Gouge" if creature == "Hill Giant" => assert_eq!(stats(&g, target), (2, 2)),
            _ => assert_eq!(g.object_view(target).zone, Zone::Graveyard, "{name}"),
        }
    }
}

#[test]
fn blockers_and_only_blockers_get_the_combat_bonus() {
    for name in [
        "Aang's Defense",
        "Evasive Maneuvers",
        "Captain's Defense",
        "Aliban's Tower",
    ] {
        let mut g = scenario(Q);
        let attacker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { blocker, attacker });
        act(&mut g, Action::FinishBlockers);
        g.state.players[0].mana = [8; 6];
        act(&mut g, Action::Pass);
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(blocker),
            },
        );
        pay(&mut g);
        settle(&mut g);
        let tower = name == "Aliban's Tower";
        assert_eq!(stats(&g, blocker), if tower { (5, 3) } else { (4, 4) });
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if tower { 0 } else { 1 }
        );
    }
}

#[test]
fn evasion_and_compulsory_blocking_change_the_legal_blocks() {
    for name in [
        "Falter",
        "Magmatic Chasm",
        "Seismic Stomp",
        "Infiltrate",
        "Alluring Scent",
        "Culling Mark",
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let flier = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let target = match name {
            "Infiltrate" | "Alluring Scent" => Some(Target::Card(attacker)),
            "Culling Mark" => Some(Target::Card(blocker)),
            _ => None,
        };
        cast(&mut g, card, target);
        settle(&mut g);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        let block = Action::Block { blocker, attacker };
        let aerial = Action::Block {
            blocker: flier,
            attacker,
        };
        if matches!(name, "Culling Mark" | "Alluring Scent") {
            reject(&mut g, Action::FinishBlockers);
            act(&mut g, block);
            if name == "Alluring Scent" {
                reject(&mut g, Action::FinishBlockers);
                act(&mut g, aerial);
            }
        } else {
            reject(&mut g, block);
            if name == "Infiltrate" {
                reject(&mut g, aerial);
            } else {
                act(&mut g, aerial);
            }
        }
        act(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn draw_counts_current_attackers_including_the_opponents() {
    let mut g = scenario(Q);
    let card = put(&mut g, P, "Keep Watch", Zone::Hand);
    let attacker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut g, attacker);
    g.state.players[0].mana = [8; 6];
    act(&mut g, Action::Pass);
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}
