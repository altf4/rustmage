use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

use crate::flows::{apply_raw_and_index, choose_targets};
#[test]
fn sacrifice_effects_offer_the_correct_permanents_to_each_player() {
    for (name, permanent, players, bonus) in [
        ("Chainer's Edict", "Grizzly Bears", "Targeted", "flash"),
        ("Clip Wings", "Shivan Dragon", "Opponent", "fly"),
        ("Crack the Earth", "Forest", "Each", ""),
        ("Cruel Edict", "Grizzly Bears", "Targeted", ""),
        ("Diabolic Edict", "Grizzly Bears", "Targeted", ""),
        ("Geth's Verdict", "Grizzly Bears", "Targeted", "lose"),
        ("Innocent Blood", "Grizzly Bears", "Each", ""),
        ("Misguided Rage", "Forest", "Targeted", ""),
        ("Perilous Research", "Forest", "Controller", "draw"),
        ("Simplify", "Glorious Anthem", "Each", ""),
        ("Tremble", "Mountain", "Each", ""),
        ("Tribute to the Wild", "Bone Saw", "Opponent", ""),
        ("Yawning Fissure", "Mountain", "Opponent", ""),
        ("Structural Collapse", "Bone Saw", "Targeted", "both"),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let mut candidates = Vec::new();
        for owner in [P, P.other()] {
            for _ in 0..2 {
                candidates.push(put(&mut g, owner, permanent, Zone::Battlefield));
            }
            if bonus == "both" {
                for _ in 0..2 {
                    put(&mut g, owner, "Island", Zone::Battlefield);
                }
            }
            if bonus == "fly" {
                put(&mut g, owner, "Grizzly Bears", Zone::Battlefield);
            }
        }
        cast(
            &mut g,
            source,
            (players == "Targeted").then_some(Target::Player(P.other())),
        );
        super::keywords::pass_pair(&mut g);
        let mut taken = [0, 0];
        while g.state.pending != Pending::Priority {
            let actor = g.actor().unwrap();
            let actions: Vec<_> = g
                .legal_actions()
                .into_iter()
                .filter_map(|a| {
                    if let Action::Sacrifice { object } = a {
                        Some(object)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(actions.len(), 2, "{name} {:?}", g.state.pending);
            assert!(actions.iter().all(|o| g.object_view(o.card).owner == actor));
            if bonus == "fly" {
                assert!(actions.iter().all(|o| candidates.contains(&o.card)));
            }
            apply_raw_and_index(&mut g, Action::Sacrifice { object: actions[0] });
            taken[actor.index()] += 1;
            assert!(taken[actor.index()] <= 2);
        }
        settle(&mut g);
        assert_eq!(
            taken,
            match players {
                "Each" => [1, 1],
                "Controller" => [1, 0],
                _ if bonus == "both" => [0, 2],
                _ => [0, 1],
            },
            "{name}"
        );
        assert_eq!(
            candidates
                .iter()
                .filter(|&&id| g.object_view(id).zone == Zone::Graveyard)
                .count(),
            if players == "Each" { 2 } else { 1 },
            "{name}"
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if bonus == "draw" { 2 } else { 0 }
        );
        assert_eq!(
            g.state.players[1].life,
            match bonus {
                "lose" => 19,
                "both" => 18,
                _ => 20,
            }
        );
    }
}

#[test]
fn additional_costs_are_paid_before_the_spell_resolves() {
    for (name, material, kind, amount) in [
        ("Raze", "Forest", "land", 0),
        ("Collateral Damage", "Grizzly Bears", "burn", 3),
        ("Costly Plunder", "Bone Saw", "draw", 2),
        ("Culling the Weak", "Grizzly Bears", "black", 4),
        ("Fiery Conclusion", "Grizzly Bears", "damage", 5),
        ("Goblin Grenade", "Raging Goblin", "burn", 5),
        ("Infernal Plunge", "Grizzly Bears", "red", 3),
        ("Magma Rift", "Forest", "damage", 5),
        ("Merciless Resolve", "Island", "draw", 2),
        ("Reckless Abandon", "Grizzly Bears", "burn", 4),
        ("Shard Volley", "Forest", "burn", 3),
        ("Wicked Reward", "Grizzly Bears", "grow", 0),
        ("Launch Party", "Grizzly Bears", "kill", 2),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let victim = put(
            &mut g,
            P.other(),
            if kind == "land" {
                "Island"
            } else {
                "Colossal Dreadmaw"
            },
            Zone::Battlefield,
        );
        reject(&mut g, Action::AnnounceCast { card });
        let fuel = put(&mut g, P, material, Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card });
        if !matches!(kind, "draw" | "red" | "black") {
            choose_targets(
                &mut g,
                &[if kind == "burn" {
                    Target::Player(P.other())
                } else {
                    Target::Card(victim)
                }],
            );
        }
        let object = g.object_ref(victim);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let object = g.object_ref(fuel);
        apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(fuel).zone, Zone::Graveyard, "{name}");
        assert_eq!(g.object_view(card).zone, Zone::Stack);
        let mana = g.state.players[0].mana;
        settle(&mut g);
        match kind {
            "burn" => assert_eq!(g.state.players[1].life, 20 - amount, "{name}"),
            "damage" => assert_eq!(g.object_view(victim).damage, amount, "{name}"),
            "kill" | "land" => {
                assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
                assert_eq!(g.state.players[1].life, 20 - amount);
            }
            "grow" => assert_eq!(stats(&g, victim), (10, 8)),
            "draw" => assert_eq!(g.state.players[0].cards_drawn_this_turn, 2),
            "red" | "black" => {
                let i = if kind == "red" { 3 } else { 2 };
                assert_eq!(g.state.players[0].mana[i], mana[i] + amount as u32);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn flashback_requires_the_printed_life_or_sacrifice_cost() {
    for (name, kind, count) in [
        ("Deep Analysis", "draw", 0),
        ("Crippling Fatigue", "shrink", 0),
        ("Lava Dart", "burn", 1),
        ("Dread Return", "reanimate", 3),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Graveyard);
        let victim = put(
            &mut g,
            P,
            "Hill Giant",
            if kind == "reanimate" {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            },
        );
        let mut fuel = vec![];
        for _ in 0..count {
            fuel.push(put(
                &mut g,
                P,
                if count == 1 {
                    "Mountain"
                } else {
                    "Grizzly Bears"
                },
                Zone::Battlefield,
            ));
        }
        if count == 0 {
            g.state.players[0].life = 2;
            reject(&mut g, Action::AnnounceFlashback { card: source });
            g.state.players[0].life = 20;
        } else {
            let mut short = g.clone();
            short.move_object(fuel[0], Zone::Graveyard);
            reject(&mut short, Action::AnnounceFlashback { card: source });
        }
        assert!(
            g.legal_actions()
                .contains(&Action::AnnounceFlashback { card: source }),
            "{name}"
        );
        act(&mut g, Action::AnnounceFlashback { card: source });
        choose_targets(
            &mut g,
            &[if matches!(kind, "draw" | "burn") {
                Target::Player(P.other())
            } else {
                Target::Card(victim)
            }],
        );
        pay_flashback(&mut g, &fuel);
        assert_eq!(
            g.state.players[0].life,
            if count == 0 { 17 } else { 20 },
            "{name}"
        );
        assert!(
            fuel.iter()
                .all(|&id| g.object_view(id).zone == Zone::Graveyard)
        );
        settle(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Exile);
        match kind {
            "reanimate" => assert!(g.on_battlefield(victim)),
            "burn" => assert_eq!(g.state.players[1].life, 19),
            "shrink" => assert_eq!(stats(&g, victim), (1, 1)),
            "draw" => assert_eq!(g.state.players[1].cards_drawn_this_turn, 2),
            _ => unreachable!(),
        }
    }
}

pub(super) fn pay_flashback(g: &mut Game, fuel: &[CardId]) {
    for _ in 0..16 {
        if g.state.announcing.is_none() {
            return;
        }
        choose(g, |a| match a {
            Action::ChooseAdditionalCost { object } => fuel.contains(&object.card),
            Action::ChooseAdditionalLife => fuel.is_empty(),
            Action::BeginOrderedCosts
            | Action::ChooseCastCost { .. }
            | Action::FinishAdditionalCostGroup
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    panic!("flashback cost not completed");
}
