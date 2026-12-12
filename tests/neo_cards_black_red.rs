//! Kamigawa: Neon Dynasty black and red card interactions, including Azusa's Many Journeys.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn place_simultaneous_triggers(g: &mut Game, target: Option<Target>) {
    loop {
        match g.state.pending {
            Pending::OrderTriggers { .. } => choose(g, |a| matches!(a, Action::PutTrigger { .. })),
            Pending::Targets { .. } => spells_and_activations::choose_target(
                g,
                target.expect("this trigger requires a target"),
            ),
            _ => return,
        }
    }
}

#[test]
fn reconfigure_equipment_pays_the_printed_cost_and_moves_its_grants() {
    for (name, power, toughness, keyword, payment) in [
        (
            "Blade of the Oni",
            5,
            5,
            Keywords::MENACE,
            [0, 0, 2, 0, 0, 2],
        ),
        (
            "Chainflail Centipede",
            2,
            2,
            Keywords::NONE,
            [0, 0, 0, 0, 0, 2],
        ),
        (
            "Leech Gauntlet",
            2,
            2,
            Keywords::LIFELINK,
            [0, 0, 0, 0, 0, 4],
        ),
        (
            "Bronzeplate Boar",
            5,
            4,
            Keywords::TRAMPLE,
            [0, 0, 0, 0, 0, 5],
        ),
        (
            "Lizard Blades",
            2,
            2,
            Keywords::DOUBLE_STRIKE,
            [0, 0, 0, 0, 0, 2],
        ),
        ("Ogre-Head Helm", 4, 4, Keywords::NONE, [0, 0, 0, 0, 0, 3]),
        ("Rabbit Battery", 3, 3, Keywords::HASTE, [0, 0, 0, 1, 0, 0]),
        ("Simian Sling", 3, 3, Keywords::NONE, [0, 0, 0, 0, 0, 2]),
    ] {
        let player = Player::P0;
        let mut g = scenario(player);
        let host = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let gear = put(&mut g, player, name, Zone::Battlefield);
        assert!(g.is_creature(gear), "{name}");
        assert!(g.keywords(gear).contains(keyword), "{name}");
        g.state.players[player.index()].mana = payment;
        act(&mut g, activate(gear, 0));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(gear),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(host),
            },
        );
        pay(&mut g);
        settle(&mut g);
        assert!(!g.is_creature(gear), "{name}");
        assert_eq!(g.state.players[player.index()].mana, [0; 6], "{name}");
        assert_eq!(stats(&g, host), (power, toughness), "{name}");
        assert!(g.keywords(host).contains(keyword), "{name}");
        if name == "Blade of the Oni" {
            assert!(g.has_subtype(host, "Demon") && g.has_subtype(host, "Bear"));
            assert_eq!(
                g.object_view(host).colors,
                (1 << ChoiceColor::Black.index()) | (1 << ChoiceColor::Green.index())
            );
        }
        let mut combat = g.clone();
        combat.begin_step(Step::BeginCombat);
        pair(&mut combat);
        act(&mut combat, Action::Attack { card: host });
        act(&mut combat, Action::FinishAttackers);
        if name == "Chainflail Centipede" {
            settle(&mut combat);
            assert_eq!(stats(&combat, host), (4, 2));
        }
        if name == "Simian Sling" {
            let blocker = put(&mut combat, player.other(), "Hill Giant", Zone::Battlefield);
            pair(&mut combat);
            act(
                &mut combat,
                Action::Block {
                    attacker: host,
                    blocker,
                },
            );
            act(&mut combat, Action::FinishBlockers);
            settle(&mut combat);
            assert_eq!(combat.state.players[player.other().index()].life, 19);
        }
        if name == "Ogre-Head Helm" {
            pair(&mut combat);
            act(&mut combat, Action::FinishBlockers);
            let object = combat.object_ref(host);
            let sacrifice = Action::Sacrifice { object };
            for _ in 0..8 {
                if combat.legal_actions().contains(&sacrifice) {
                    break;
                }
                act(&mut combat, Action::Pass);
            }
            act(&mut combat, sacrifice);
            settle(&mut combat);
            assert_eq!(combat.object_view(host).zone, Zone::Graveyard);
            assert_eq!(combat.hand_count(player), 3);
        }
        g.state.players[player.index()].mana = payment;
        act(&mut g, activate(gear, 1));
        pay(&mut g);
        settle(&mut g);
        assert!(g.is_creature(gear), "{name}");
        assert_eq!(stats(&g, host), (2, 2), "{name}");
    }
}

#[path = "neo_cards_black_red/attachments.rs"]
mod attachments;
#[path = "neo_cards_black_red/legends_and_artifacts.rs"]
mod legends_and_artifacts;
#[path = "neo_cards_black_red/modified.rs"]
mod modified;
#[path = "neo_cards_black_red/ninjas.rs"]
mod ninjas;
#[path = "neo_cards_black_red/sagas.rs"]
mod sagas;
#[path = "neo_cards_black_red/spells_and_activations.rs"]
mod spells_and_activations;
