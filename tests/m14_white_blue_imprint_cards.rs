use crate::{activation, flows::advance, forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Exile, Hand};
use rustmage_core::engine::*;

#[test]
fn arcanist_decline_and_split_instant_imprint_both_fix_the_payment_in_advance() {
    let mut g = scenario(P);
    let [mage, split, sorcery] =
        ["Elite Arcanist", "Thrash // Threat", "Divination"].map(|name| put(&mut g, P, name, Hand));
    cast(&mut g, mage, None);
    advance(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    assert!(g.observe(Q).effect_choice.is_none());
    let object = g.object_ref(sorcery);
    reject(&mut g, Action::SelectResolutionExile { object });
    for accepted in [false, true] {
        let mut child = g.clone();
        let x = if accepted {
            let object = child.object_ref(split);
            branch(&mut child, Action::SelectResolutionExile { object });
            assert_eq!(child.object_view(split).zone, Exile);
            6
        } else {
            branch(&mut child, Action::DeclineEffectPayment);
            assert_eq!(child.object_view(split).zone, Hand);
            0
        };
        child.state.objects[mage as usize].summoning_sick = false;
        child.state.players[0].mana = [0, 0, 0, 0, 0, x];
        branch(&mut child, activation(mage, 0));
        reject(&mut child, Action::ChooseX { value: 2 });
        if child.state.announcing.is_some() {
            pay(&mut child);
        }
        assert_eq!(child.state.stack.last().unwrap().x, Some(x));
        assert!(child.object_view(mage).tapped);
        assert_eq!(child.state.players[0].mana, [0; 6]);
        if accepted {
            child.move_object(split, Hand);
            child.move_object(split, Exile);
        }
        settle(&mut child);
        assert!(child.observe(P).resolution_free_casts.is_none());
        assert_eq!(child.object_view(sorcery).zone, Hand);
    }
}
