//! Removing a blocker does not make the attacking creature unblocked.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::Counters, engine::*};

#[test]
fn labyrinth_makes_colorless_or_taps_to_remove_either_combatant() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Labyrinth of Skophos", Zone::Hand);
    branch(&mut g, Action::PlayLand { card: land });
    let idle = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mut mana = g.clone();
    mana.state.players[p.index()].mana = [0; 6];
    branch(
        &mut mana,
        Action::ActivateMana {
            card: land,
            ability: 0,
            production: [0, 0, 0, 0, 0, 1],
            counter_payment: Counters::default(),
            payment: [0; 6],
        },
    );
    assert_eq!(mana.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert!(mana.object_view(land).tapped);
    let announce = Action::AnnounceActivate {
        card: land,
        ability: 1,
        counter_payment: Counters::default(),
    };
    reject(&mut g, announce.clone());
    g.begin_step(Step::BeginCombat);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, announce.clone());
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    branch(&mut g, announce);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    for victim in [attacker, blocker] {
        let mut game = g.clone();
        aim(&mut game, Target::Card(victim));
        pay(&mut game);
        assert!(game.object_view(land).tapped);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        settle(&mut game);
        assert!(game.object_view(attacker).tapped);
        assert!(!game.object_view(blocker).tapped);
        assert!(game.state.blocks.is_empty());
        if victim == attacker {
            assert!(game.state.attackers.is_empty());
        } else {
            assert!(game.state.attackers[0].blocked);
            assert!(!game.state.blocking.contains(&blocker));
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.players[p.other().index()].life, 20);
        for id in [attacker, blocker] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        }
    }
}
