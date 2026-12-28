//! Artifact destruction for exactly the declared mana value.
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::engine::*;

#[test]
fn artifact_activations_check_live_types_and_charge_for_each_x() {
    let p = Player::P0;
    let q = Player::P1;
    for (name, kami) in [("Gorilla Shaman", false), ("Hearth Kami", true)] {
        let mut base = scenario(p);
        let source = put(&mut base, p, name, Zone::Battlefield);
        let zero = put(&mut base, p, "Bone Saw", Zone::Battlefield);
        let two = put(&mut base, q, "Prophetic Prism", Zone::Battlefield);
        let animated = put(&mut base, q, "Manakin", Zone::Battlefield);
        let bear = put(&mut base, p, "Grizzly Bears", Zone::Battlefield);
        let exact = if kami { 2 } else { 5 };
        base.state.players[0].mana = [0, 0, 0, 0, 0, exact - 1];
        let mut short = base.clone();
        announce_activation(&mut short, source, 0);
        reject(&mut short, Action::ChooseX { value: 2 });
        base.state.players[0].mana[5] = exact;
        announce_activation(&mut base, source, 0);
        reject(&mut base, Action::ChooseX { value: 1 });
        for (value, recipient, price) in [
            (0, zero, u32::from(!kami)),
            (2, two, exact),
            (2, animated, exact),
        ] {
            let mut g = base.clone();
            apply_raw_and_index(&mut g, Action::ChooseX { value });
            for wrong in [bear, if value == 0 { two } else { zero }] {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(wrong),
                    },
                );
            }
            if !kami && recipient == animated {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(animated),
                    },
                );
                continue;
            }
            choose_targets(&mut g, &[Target::Card(recipient)]);
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                apply_raw_and_index(
                    &mut g,
                    Action::PayCosts {
                        payment: [0, 0, 0, 0, 0, price],
                    },
                );
            }
            assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 0, exact - price]);
            assert_eq!(
                g.object_view(source).zone,
                if kami {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(g.object_view(recipient).zone, Zone::Battlefield);
            let mut changed = g.clone();
            changed.move_object(recipient, Zone::Exile);
            changed.move_object(recipient, Zone::Battlefield);
            settle(&mut changed);
            assert!(changed.on_battlefield(recipient));
            settle(&mut g);
            assert_eq!(g.object_view(recipient).zone, Zone::Graveyard);
            assert!(g.on_battlefield(bear));
        }
    }
}
