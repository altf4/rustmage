//! Attack, block, tap and combat damage events.
use crate::flows::{advance, attack, resolve, start_step};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn attack_together(g: &mut Game, attackers: &[CardId]) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn attacking_boosts_the_attacker() {
    for (name, p, t) in [
        ("Benalish Veteran", 1, 1),
        ("Borderland Marauder", 2, 0),
        ("Bramble Creeper", 5, 0),
        ("Brazen Wolves", 2, 0),
        ("Charging Griffin", 1, 1),
        ("Charging Paladin", 0, 3),
        ("Graceful Cat", 1, 1),
        ("Hollow Dogs", 2, 0),
        ("Hungry Spriggan", 3, 3),
        ("Lurking Nightstalker", 2, 0),
        ("Ravenous Skirge", 2, 0),
        ("Reckless Pangolin", 1, 1),
        ("Steadfast Cathar", 0, 2),
        ("Wei Ambush Force", 2, 0),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let before = stats(&g, id);
        attack_together(&mut g, &[id, other]);
        resolve(&mut g);
        assert_eq!(stats(&g, id), (before.0 + p, before.1 + t), "{name}");
        assert_eq!(stats(&g, other), (2, 2));
    }
}

#[test]
fn attacking_alone_excludes_a_second_attacker() {
    for (name, p, t) in [
        ("Lunk Errant", 1, 1),
        ("Reckless Ogre", 3, 0),
        ("Rogue Kavu", 2, 0),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let before = stats(&g, id);
        let mut grouped = g.clone();
        attack_together(&mut grouped, &[id, other]);
        resolve(&mut grouped);
        assert_eq!(stats(&grouped, id), before);
        attack(&mut g, id);
        resolve(&mut g);
        assert_eq!(stats(&g, id), (before.0 + p, before.1 + t), "{name}");
        assert_eq!(
            g.keywords(id).contains(Keywords::TRAMPLE),
            name == "Lunk Errant"
        );
    }
}

#[test]
fn attacker_targets_can_change_the_blocking_step() {
    for name in [
        "Burrenton Shield-Bearers",
        "Chasm Drake",
        "Dauntless Aven",
        "Grotag Thrasher",
        "Heavenly Qilin",
        "Kinsbaile Balloonist",
        "Kinscaer Harpoonist",
        "Rhox Veteran",
        "Territorial Hammerskull",
        "Trained Condor",
        "Triceraton Regenta",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let foe = put(
            &mut g,
            Q,
            if name == "Kinscaer Harpoonist" {
                "Shimmerscale Drake"
            } else {
                "Bear Cub"
            },
            Zone::Battlefield,
        );
        let aim = if matches!(
            name,
            "Grotag Thrasher" | "Rhox Veteran" | "Territorial Hammerskull" | "Kinscaer Harpoonist"
        ) {
            foe
        } else {
            friend
        };
        attack_together(&mut g, &[id, friend]);
        triggered(&mut g, &[Target::Card(aim)]);
        match name {
            "Burrenton Shield-Bearers" => assert_eq!(stats(&g, friend), (2, 5)),
            "Dauntless Aven" | "Triceraton Regenta" => assert!(!g.object_view(friend).tapped),
            "Grotag Thrasher" => {
                advance(&mut g, |g| g.state.pending == Pending::Blockers);
                reject(
                    &mut g,
                    Action::Block {
                        attacker: id,
                        blocker: foe,
                    },
                );
            }
            "Rhox Veteran" => {
                assert!(g.object_view(foe).tapped);
                assert_eq!(stats(&g, friend), (3, 2));
            }
            "Territorial Hammerskull" => assert!(g.object_view(foe).tapped),
            "Kinscaer Harpoonist" => assert!(!g.keywords(foe).contains(Keywords::FLYING)),
            _ => assert!(g.keywords(friend).contains(Keywords::FLYING), "{name}"),
        }
    }
}

#[test]
fn attack_boosts_members_of_a_subtype_even_if_not_attacking() {
    for (name, toughness) in [("Goblin General", 3), ("Riot Ringleader", 2)] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let ally = put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Woodland Changeling", Zone::Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        attack(&mut g, id);
        resolve(&mut g);
        assert_eq!(stats(&g, ally), (3, toughness));
        assert_eq!(stats(&g, enemy), (2, 2));
        assert_eq!(stats(&g, bear), (2, 2));
    }
}

#[test]
fn scry_on_attack_can_move_the_top_card_to_the_bottom() {
    for name in ["Lothlórien Lookout", "Sigiled Skink"] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let card = put(&mut g, P, "Island", Zone::Library);
        attack(&mut g, id);
        pass_pair(&mut g);
        act(
            &mut g,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Bottom,
            },
        );
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].library.first(), Some(&card));
    }
}

#[test]
fn attack_and_tap_events_change_life_before_blockers() {
    for (name, us, them) in [
        ("Boomerang, Blade Flinger", 21, 19),
        ("Goblin Medics", 20, 19),
        ("Night Market Lookout", 21, 19),
        ("Spireside Infiltrator", 20, 19),
        ("Vampire Envoy", 21, 20),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        attack(&mut g, id);
        triggered(
            &mut g,
            (name == "Goblin Medics")
                .then_some(Target::Player(Q))
                .as_slice(),
        );
        assert_eq!(g.state.players[P.index()].life, us, "{name}");
        assert_eq!(g.state.players[Q.index()].life, them, "{name}");
    }
}

#[test]
fn targeted_step_triggers_check_our_turn() {
    for (name, p, t, step) in [
        ("Advocate of the Beast", 3, 3, Step::End),
        ("Anointed Deacon", 4, 2, Step::BeginCombat),
        ("Haradrim Spearmaster", 3, 2, Step::BeginCombat),
    ] {
        for active in [P, Q] {
            let mut g = scenario(active);
            put(&mut g, P, name, Zone::Battlefield);
            let id = put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
            start_step(&mut g, step);
            triggered(&mut g, (active == P).then_some(Target::Card(id)).as_slice());
            assert_eq!(
                stats(&g, id),
                if active == P { (p, t) } else { (2, 2) },
                "{name}"
            );
        }
    }
}

fn block_with(g: &mut Game, attacker: CardId, blockers: &[CardId]) {
    attack(g, attacker);
    advance(g, |g| g.state.pending == Pending::Blockers);
    for &blocker in blockers {
        act(g, Action::Block { attacker, blocker });
    }
    act(g, Action::FinishBlockers);
}

#[test]
fn blocking_once_or_twice_triggers_only_the_printed_number() {
    for (name, p, t, per_blocker) in [
        ("Cave Tiger", 1, 1, true),
        ("Deeproot Warrior", 1, 1, false),
        ("Deepwood Wolverine", 2, 0, false),
        ("Dwarven Berserker", 3, 0, false),
        ("Norwood Warrior", 1, 1, false),
        ("Rabid Wolverines", 1, 1, true),
        ("Slashing Tiger", 2, 2, false),
        ("Snorting Gahr", 2, 2, false),
        ("Viashino Weaponsmith", 2, 2, true),
    ] {
        for count in [1, 2] {
            let mut g = scenario(P);
            let id = put(&mut g, P, name, Zone::Battlefield);
            let a = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let b = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let before = stats(&g, id);
            block_with(&mut g, id, &[a, b][..count]);
            resolve(&mut g);
            let n = if per_blocker { count as i128 } else { 1 };
            assert_eq!(
                stats(&g, id),
                (before.0 + p * n, before.1 + t * n),
                "{name}"
            );
            assert_eq!(
                g.keywords(id).contains(Keywords::TRAMPLE),
                name == "Dwarven Berserker"
            );
        }
    }
}

#[test]
fn effects_of_becoming_blocked_happen_before_damage() {
    for name in [
        "Alley Grifters",
        "Kolaghan Aspirant",
        "Somberwald Vigilante",
        "Karplusan Wolverine",
        "Sacred Prey",
        "Saprazzan Raider",
        "Silkenfist Fighter",
        "Slate Street Ruffian",
        "Vedalken Ghoul",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        assert_eq!(g.object_view(id).snow, name == "Karplusan Wolverine");
        let discard = put(&mut g, Q, "Forest", Zone::Hand);
        block_with(&mut g, id, &[blocker]);
        triggered(
            &mut g,
            (name == "Karplusan Wolverine")
                .then_some(Target::Card(blocker))
                .as_slice(),
        );
        match name {
            "Alley Grifters" | "Slate Street Ruffian" => {
                assert_eq!(g.object_view(discard).zone, Zone::Graveyard)
            }
            "Sacred Prey" => assert_eq!(g.state.players[P.index()].life, 21),
            "Saprazzan Raider" => assert_eq!(g.object_view(id).zone, Zone::Hand),
            "Silkenfist Fighter" => assert!(!g.object_view(id).tapped),
            "Vedalken Ghoul" => assert_eq!(g.state.players[Q.index()].life, 16),
            _ => assert_eq!(g.object_view(blocker).damage, 1, "{name}"),
        }
    }
}

#[test]
fn blocking_a_flier_differs_from_blocking_a_ground_creature() {
    for (name, p, t) in [("Ezuri's Archers", 3, 0), ("Woolly Spider", 0, 2)] {
        let mut g = scenario(P);
        let id = put(&mut g, Q, name, Zone::Battlefield);
        let ground = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let flyer = put(&mut g, P, "Shimmerscale Drake", Zone::Battlefield);
        let before = stats(&g, id);
        let mut plain = g.clone();
        block_with(&mut plain, ground, &[id]);
        resolve(&mut plain);
        assert_eq!(stats(&plain, id), before);
        block_with(&mut g, flyer, &[id]);
        resolve(&mut g);
        assert_eq!(stats(&g, id), (before.0 + p, before.1 + t));
    }
}

#[test]
fn combat_damage_pays_out_after_the_hit() {
    for name in [
        "Bloodcrazed Neonate",
        "Erdwal Ripper",
        "Slith Ascendant",
        "Stromkirk Patrol",
        "Jhessian Thief",
        "Initiate's Companion",
        "Leyline Phantom",
        "Zombie Cannibal",
        "Crosstown Courier",
        "Reef Pirates",
        "Saltwater Stalwart",
        "Furnace Scamp",
        "Impaler Shrike",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let grave = put(&mut g, Q, "Island", Zone::Graveyard);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        g.state.objects[land as usize].tapped = true;
        let power = stats(&g, id).0;
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        if name == "Bloodcrazed Neonate" {
            reject(&mut g, Action::FinishAttackers);
        }
        act(&mut g, Action::Attack { card: id });
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.state.players[Q.index()].life, 20 - power, "{name}");
        let aim = match name {
            "Initiate's Companion" => Some(Target::Card(land)),
            "Zombie Cannibal" => Some(Target::Card(grave)),
            "Saltwater Stalwart" => Some(Target::Player(P)),
            _ => None,
        };
        if name == "Furnace Scamp" {
            let mut prevented = g.clone();
            with_prevented_zone_move(g.object_ref(id), || triggered(&mut prevented, &[]));
            assert!(prevented.on_battlefield(id));
            assert_eq!(prevented.state.players[Q.index()].life, 20 - power - 3);
        }
        triggered(&mut g, aim.as_slice());
        match name {
            "Jhessian Thief" | "Saltwater Stalwart" => {
                assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1)
            }
            "Initiate's Companion" => assert!(!g.object_view(land).tapped),
            "Leyline Phantom" => assert_eq!(g.object_view(id).zone, Zone::Hand),
            "Zombie Cannibal" => assert_eq!(g.object_view(grave).zone, Zone::Exile),
            "Crosstown Courier" => assert_eq!(g.state.players[Q.index()].library.len(), 6),
            "Reef Pirates" => assert_eq!(g.state.players[Q.index()].library.len(), 7),
            "Furnace Scamp" => {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
                assert_eq!(g.state.players[Q.index()].life, 16);
            }
            "Impaler Shrike" => {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
                assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 3);
            }
            _ => assert_eq!(g.object_view(id).counters.plus_one, 1, "{name}"),
        }
    }
}

#[test]
fn printed_combat_damage_trigger_also_fires_when_blocked() {
    let mut g = scenario(P);
    let phantom = put(&mut g, P, "Leyline Phantom", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let bystander = put(&mut g, P, "Leyline Phantom", Zone::Battlefield);
    block_with(&mut g, phantom, &[blocker]);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 20);
    assert_eq!(g.object_view(phantom).zone, Zone::Hand);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(bystander).zone, Zone::Battlefield);
}
