//! A mandatory, untargeted choice between allied colors.
use crate::flows::{advance, apply_raw_and_index, resolve};
use crate::keywords::pay_activation;
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn harpy_and_zombie_may_return_themselves_and_retain_distinct_activations() {
    for (name, second, wrong) in [
        ("Cavern Harpy", "Merfolk of the Pearl Trident", "Hill Giant"),
        ("Lava Zombie", "Hill Giant", "Merfolk of the Pearl Trident"),
    ] {
        let mut g = scenario(P);
        let black = put(&mut g, P, "Walking Corpse", Zone::Battlefield);
        let ally = put(&mut g, P, second, Zone::Battlefield);
        let enemy = put(&mut g, Q, second, Zone::Battlefield);
        let excluded = put(&mut g, P, wrong, Zone::Battlefield);
        g.state.objects[ally as usize].gained_keywords = Keywords::PROTECTION_BLACK;
        let source = play(&mut g, name);
        advance(&mut g, |g| {
            matches!(g.state.pending, Pending::EffectChoice { .. })
        });
        let choice = g.observe(P).effect_choice.unwrap();
        assert_eq!(choice.kind, EffectChoiceKind::ReturnToHand);
        assert_eq!(choice.candidates.len(), 3);
        for id in [enemy, excluded] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        for id in [source, black] {
            let mut branch = g.clone();
            let object = g.object_ref(id);
            apply_raw_and_index(&mut branch, Action::ChooseEffectObject { object });
            resolve(&mut branch);
            assert_eq!(branch.object_view(id).zone, Zone::Hand);
        }
        let object = g.object_ref(ally);
        act(&mut g, Action::ChooseEffectObject { object });
        resolve(&mut g);
        assert_eq!(g.object_view(ally).zone, Zone::Hand);
        if name == "Cavern Harpy" {
            assert!(g.keywords(source).contains(Keywords::FLYING));
            pay_activation(&mut g, source, 0, [0; 6], None);
            assert_eq!(g.state.players[P.index()].life, 19);
            assert!(g.on_battlefield(source));
            resolve(&mut g);
            assert_eq!(g.object_view(source).zone, Zone::Hand);
        } else {
            for amount in [5, 6] {
                pay_activation(&mut g, source, 0, [0, 0, 0, 0, 0, 2], None);
                resolve(&mut g);
                assert_eq!(stats(&g, source), (amount, 3));
            }
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, source), (4, 3));
        }
    }
}
