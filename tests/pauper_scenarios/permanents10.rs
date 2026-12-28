//! Enchantment triggers distinguish the Aura from its bearer, even after a move.
use super::keywords::pass_pair;
use super::permanents::{activate, play, resolve_on};
use crate::flows::{announce_activation, apply_raw_and_index, start_step};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn can_tap_for_mana(g: &Game, source: CardId) -> bool {
    g.legal_actions().iter().any(
        |a| matches!(a,Action::ActivateMana{card,..}|Action::AnnounceMana{card,..}if *card==source),
    )
}
fn reject_cast_target(g: &Game, name: &str, invalid: CardId) {
    let mut copy = g.clone();
    let card = put(&mut copy, P, name, Zone::Hand);
    act(&mut copy, Action::AnnounceCast { card });
    reject(
        &mut copy,
        Action::ChooseTarget {
            target: Target::Card(invalid),
        },
    );
}

#[test]
fn enchanted_lands_and_artifacts_trigger_once_for_each_actual_tap() {
    for (name, bearer) in [
        ("Brink of Disaster", "Forest"),
        ("Brink of Disaster", "Hill Giant"),
        ("Uncontrolled Infestation", "Evolving Wilds"),
        ("Psychic Venom", "Forest"),
        ("Relic Putrescence", "Prismatic Lens"),
    ] {
        let mut g = scenario(P);
        let victim = put(&mut g, Q, bearer, Zone::Battlefield);
        let other = put(&mut g, Q, "Forest", Zone::Battlefield);
        if name == "Uncontrolled Infestation" {
            reject_cast_target(&g, name, other);
        }
        let aura = play(&mut g, name, Some(Target::Card(victim)));
        g.tap_objects_as(Q, &[other]);
        assert!(g.state.pending_triggers.is_empty());
        g.tap_objects_as(Q, &[victim]);
        g.tap_objects_as(Q, &[victim]);
        assert_eq!(g.state.pending_triggers.len(), 1, "{name}");
        g.prepare_triggers();
        settle(&mut g);
        match name {
            "Psychic Venom" => {
                assert_eq!(g.state.players[Q.index()].life, 18);
                assert_eq!(g.state.players[P.index()].life, 20);
            }
            "Relic Putrescence" => {
                assert_eq!(g.state.players[Q.index()].player_counters().poison, 1);
                assert_eq!(g.state.players[P.index()].player_counters().poison, 0);
            }
            _ => {
                assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
                assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn targeting_the_bearer_triggers_exile_destruction_or_release_as_printed() {
    for (name, zone) in [
        ("Crystallization", Zone::Exile),
        ("Spinal Graft", Zone::Graveyard),
        ("Ice Cage", Zone::Battlefield),
        ("Sleeping Potion", Zone::Battlefield),
        ("Spectral Prison", Zone::Battlefield),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        let tapper = put(&mut g, P, "Tyrant's Machine", Zone::Battlefield);
        let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        assert_eq!(g.object_view(unit).tapped, name == "Sleeping Potion");
        if name == "Spinal Graft" {
            assert_eq!(stats(&g, unit), (5, 5));
        }
        if matches!(name, "Crystallization" | "Ice Cage") {
            assert_eq!(can_tap_for_mana(&g, unit), name != "Ice Cage");
            let mut turn = g.clone();
            turn.state.active = Q;
            assert!(!turn.can_block_pair(unit, other));
        }
        if matches!(name, "Sleeping Potion" | "Spectral Prison") {
            g.state.objects[unit as usize].tapped = true;
            g.untap_active_player();
            assert!(g.object_view(unit).tapped);
        }
        resolve_on(&mut g, "Giant Growth", other);
        assert!(g.on_battlefield(aura));
        let mut ability = g.clone();
        activate(&mut ability, tapper, 0, Some(Target::Card(unit)));
        assert_eq!(
            ability.on_battlefield(aura),
            name == "Spectral Prison",
            "{name}"
        );
        assert_eq!(ability.object_view(unit).zone, zone, "{name}");
        resolve_on(&mut g, "Giant Growth", unit);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard, "{name}");
        assert_eq!(g.object_view(unit).zone, zone, "{name}");
        if zone == Zone::Battlefield {
            assert_eq!(stats(&g, unit), (5, 5));
        }
    }
}

#[test]
fn activated_aura_moves_transfer_the_effect_and_respect_other_target_restrictions() {
    for name in ["Detainment Spell", "Stasis Cell", "Kjeldoran Pride"] {
        let mut g = scenario(P);
        let old = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        let new = put(&mut g, P, "Palladium Myr", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(old)));
        assert_eq!(can_tap_for_mana(&g, old), name != "Detainment Spell");
        assert_eq!(
            stats(&g, old),
            if name == "Kjeldoran Pride" {
                (3, 4)
            } else {
                (2, 2)
            }
        );
        let mut copy = g.clone();
        announce_activation(&mut copy, aura, 0);
        let same = Action::ChooseTarget {
            target: Target::Card(old),
        };
        assert_eq!(
            copy.legal_actions().contains(&same),
            name != "Kjeldoran Pride"
        );
        activate(&mut g, aura, 0, Some(Target::Card(new)));
        assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(new)));
        assert!(can_tap_for_mana(&g, old));
        assert_eq!(can_tap_for_mana(&g, new), name != "Detainment Spell");
        assert_eq!(stats(&g, old), (2, 2));
        assert_eq!(
            stats(&g, new),
            if name == "Kjeldoran Pride" {
                (3, 4)
            } else {
                (2, 2)
            }
        );
        g.tap_objects_as(P, &[old, new]);
        g.untap_active_player();
        assert!(!g.object_view(old).tapped);
        assert_eq!(g.object_view(new).tapped, name == "Stasis Cell");
    }
}

#[test]
fn aura_eligibility_rechecks_live_tap_power_and_color_restrictions() {
    for name in [
        "Entangling Vines",
        "Glimmerdust Nap",
        "Runner's Bane",
        "Call to Serve",
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let invalid = put(
            &mut g,
            P,
            if name == "Call to Serve" {
                "Walking Corpse"
            } else {
                "Shivan Dragon"
            },
            Zone::Battlefield,
        );
        if matches!(name, "Entangling Vines" | "Glimmerdust Nap") {
            g.tap_objects_as(P, &[unit]);
        }
        reject_cast_target(&g, name, invalid);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        if name == "Call to Serve" {
            assert_eq!(stats(&g, unit), (4, 5));
            assert!(g.has_subtype(unit, "Angel") && g.has_subtype(unit, "Giant"));
            assert!(g.keywords(unit).contains(Keywords::FLYING));
            g.set_color_effects(&[unit], 4, AnimationDuration::EndOfTurn);
            g.state_based_actions();
            assert!(!g.has_subtype(unit, "Angel"));
        } else {
            assert!(g.object_view(unit).tapped);
            g.untap_active_player();
            assert!(g.object_view(unit).tapped);
            if name == "Runner's Bane" {
                resolve_on(&mut g, "Giant Growth", unit);
            } else {
                g.state.objects[unit as usize].tapped = false;
                g.state_based_actions();
            }
        }
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard, "{name}");
    }
}

#[test]
fn coral_net_grants_the_bearers_controller_the_discard_decision() {
    for name in ["Bear Cub", "Savannah Lions"] {
        let mut g = scenario(P);
        let wrong = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let unit = put(&mut g, Q, name, Zone::Battlefield);
        let card = put(&mut g, Q, "Forest", Zone::Hand);
        reject_cast_target(&g, "Coral Net", wrong);
        let aura = play(&mut g, "Coral Net", Some(Target::Card(unit)));
        start_step(&mut g, Step::Upkeep);
        assert!(g.state.stack.is_empty());
        g.state.active = Q;
        start_step(&mut g, Step::Upkeep);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(Q));
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineEffectPayment);
        settle(&mut skip);
        assert_eq!(skip.object_view(unit).zone, Zone::Graveyard);
        assert_eq!(skip.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(skip.object_view(card).zone, Zone::Hand);
        apply_raw_and_index(&mut g, Action::Discard { card });
        if g.legal_actions().contains(&Action::FinishEffectChoice) {
            act(&mut g, Action::FinishEffectChoice);
        }
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert!(g.on_battlefield(unit));
        g.set_color_effects(&[unit], 2, AnimationDuration::EndOfTurn);
        g.state_based_actions();
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    }
}

#[test]
fn untargeted_death_triggers_distinguish_any_creature_from_the_bearer() {
    for name in ["Yoke of the Damned", "Soul-Strike Technique"] {
        let mut g = scenario(P);
        let top = put(&mut g, P, "Bear Cub", Zone::Library);
        let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(unit)));
        resolve_on(&mut g, "Murder", other);
        assert_eq!(g.object_view(top).zone, Zone::Library);
        if name == "Soul-Strike Technique" {
            assert_eq!(stats(&g, unit), (4, 4));
            assert!(g.keywords(unit).contains(Keywords::VIGILANCE));
            resolve_on(&mut g, "Murder", unit);
            assert!(g.is_face_down(g.object_ref(top)));
            assert_eq!(stats(&g, top), (2, 2));
            assert_eq!(g.object_view(top).controller, P);
            assert!(g.observe(Q).face_down_permanents[0].underlying.is_none());
            assert!(g.observe(P).last_manifest_dread.is_none());
        }
        assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    }
}

#[test]
fn enchanted_sources_gain_and_lose_their_own_or_team_keywords() {
    for name in ["Fledgling Osprey", "Skyrider Trainee", "Gate Hound"] {
        let mut g = scenario(P);
        let unit = play(&mut g, name, None);
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let kw = if name == "Gate Hound" {
            Keywords::VIGILANCE
        } else {
            Keywords::FLYING
        };
        let gear = play(&mut g, "Bone Saw", None);
        activate(&mut g, gear, 0, Some(Target::Card(unit)));
        assert!(!g.keywords(unit).contains(kw));
        let aura = play(&mut g, "Holy Strength", Some(Target::Card(unit)));
        assert!(g.keywords(unit).contains(kw), "{name}");
        assert_eq!(g.keywords(ally).contains(kw), name == "Gate Hound");
        assert!(!g.keywords(enemy).contains(kw));
        g.move_object(aura, Zone::Graveyard);
        assert!(!g.keywords(unit).contains(kw));
        assert!(!g.keywords(ally).contains(kw));
    }
}
