//! Cross-card interactions from the Journey into Nyx release notes.
use crate::support::*;
use rustmage as _;
use rustmage_core::engine::*;

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(g: &mut Game, card: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

#[test]
fn harvestguard_prevents_the_damage_but_magma_spray_still_exiles_on_a_later_death() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let alseids = put(&mut g, P, "Harvestguard Alseids", Zone::Hand);
    cast(&mut g, alseids, None);
    passes(&mut g);
    target(&mut g, bear);
    settle(&mut g);
    let mut unsprayed = g.clone();
    let spray = put(&mut g, P, "Magma Spray", Zone::Hand);
    cast(&mut g, spray, Some(Target::Card(bear)));
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert_eq!(g.object_view(bear).damage, 0);
    for (game, destination) in [(&mut unsprayed, Zone::Graveyard), (&mut g, Zone::Exile)] {
        let murder = put(game, P, "Murder", Zone::Hand);
        cast(game, murder, Some(Target::Card(bear)));
        settle(game);
        assert_eq!(game.object_view(bear).zone, destination);
        assert!(game.on_battlefield(alseids));
    }
}

#[test]
fn a_combat_trigger_cannot_sacrifice_a_departed_aura_or_another_copy_of_it() {
    for (name, permanent) in [
        ("Mortal Obstinacy", "Font of Return"),
        ("Flamespeaker's Will", "Bonesplitter"),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let idle = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let victim = put(&mut g, Q, permanent, Zone::Battlefield);
        let [aura, copy] = [attacker, idle].map(|host| {
            let card = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, card, Some(Target::Card(host)));
            settle(&mut g);
            card
        });
        assert_eq!(stats(&g, attacker), (3, 3));
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        passes(&mut g);
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        assert_eq!(g.state.players[Q.index()].life, 17);
        target(&mut g, victim);
        let sacrifice = |object| {
            if name == "Mortal Obstinacy" {
                Action::Sacrifice { object }
            } else {
                Action::ChooseAdditionalCost { object }
            }
        };
        let offer = sacrifice(g.object_ref(aura));
        let wrong = sacrifice(g.object_ref(copy));

        let mut paid = g.clone();
        passes(&mut paid);
        reject(&mut paid, wrong.clone());
        act(&mut paid, offer.clone());
        if name == "Flamespeaker's Will" {
            act(&mut paid, Action::PayResolutionMana { payment: [0; 6] });
        }
        settle(&mut paid);
        for id in [aura, victim] {
            assert_eq!(paid.object_view(id).zone, Zone::Graveyard);
        }
        assert!(paid.on_battlefield(copy));

        for control_change in [false, true] {
            let mut gone = g.clone();
            if control_change {
                gone.change_controller(gone.object_ref(attacker), Q);
                gone.state_based_actions();
            } else {
                let disenchant = put(&mut gone, Q, "Disenchant", Zone::Hand);
                gone.state.players[Q.index()].mana = [1, 0, 0, 0, 0, 1];
                act(&mut gone, Action::Pass);
                cast(&mut gone, disenchant, Some(Target::Card(aura)));
                passes(&mut gone);
            }
            assert_eq!(gone.object_view(aura).zone, Zone::Graveyard);
            assert_eq!(stats(&gone, attacker), (2, 2));
            assert_eq!(gone.state.stack.len(), 1);
            passes(&mut gone);
            reject(&mut gone, offer.clone());
            reject(&mut gone, wrong.clone());
            reject(&mut gone, Action::PayResolutionMana { payment: [0; 6] });
            if gone
                .legal_actions()
                .contains(&Action::DeclineResolutionMana)
            {
                act(&mut gone, Action::DeclineResolutionMana);
            }
            settle(&mut gone);
            assert!(gone.on_battlefield(victim));
            assert!(gone.on_battlefield(copy));
        }
    }
}
