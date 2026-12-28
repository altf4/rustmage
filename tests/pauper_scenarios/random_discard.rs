//! Automatic discard costs are paid after targets and before resolution.
use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn discard(g: &mut Game, card: CardId, payment: Mana) {
    let object = g.object_ref(card);
    reject(g, Action::ChooseAdditionalCost { object });
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    apply_raw_and_index(g, Action::PayCosts { payment });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn damage_spells_discard_as_a_cost() {
    for (name, generic, damage) in [
        ("Acceptable Losses", 3, 5),
        ("Sonic Burst", 1, 4),
        ("Sonic Seizure", 0, 3),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let creature = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
        let payment = [0, 0, 0, 1, 0, generic];
        g.state.players[0].mana = payment;
        reject(&mut g, Action::AnnounceCast { card });
        let fuel = put(&mut g, P, "Island", Zone::Hand);
        apply_raw_and_index(&mut g, Action::AnnounceCast { card });
        let target = if name == "Acceptable Losses" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
            Target::Card(creature)
        } else {
            Target::Player(Q)
        };
        choose_targets(&mut g, &[target]);
        discard(&mut g, fuel, payment);
        assert_eq!(g.object_view(card).zone, Zone::Stack);
        assert_eq!(g.object_view(creature).damage, 0);
        assert_eq!(g.state.players[1].life, 20);
        settle(&mut g);
        if target == Target::Player(Q) {
            assert_eq!(g.state.players[1].life, 20 - damage);
        } else {
            assert_eq!(g.object_view(creature).damage, damage);
        }
    }
}

#[test]
fn creatures_discard_before_damage_or_temporary_growth() {
    for (name, red, boost, first, mage) in [
        ("Mage il-Vec", 0, 0, false, true),
        ("Pardic Lancer", 0, 1, true, false),
        ("Pardic Swordsmith", 1, 2, false, false),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let before = stats(&g, card);
        let payment = [0, 0, 0, red, 0, 0];
        g.state.players[0].mana = payment;
        let activate = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut g, activate.clone());
        let fuel = put(&mut g, P, "Forest", Zone::Hand);
        apply_raw_and_index(&mut g, activate);
        if mage {
            choose_targets(&mut g, &[Target::Player(Q)]);
        }
        discard(&mut g, fuel, payment);
        assert_eq!(g.object_view(card).tapped, mage);
        assert_eq!(stats(&g, card), before);
        assert_eq!(g.state.players[1].life, 20);
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if mage { 19 } else { 20 });
        assert_eq!(stats(&g, card), (before.0 + boost, before.1));
        assert_eq!(g.keywords(card).contains(Keywords::FIRST_STRIKE), first);
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, card), before);
        assert!(!g.keywords(card).contains(Keywords::FIRST_STRIKE));
    }
}
