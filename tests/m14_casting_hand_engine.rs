//! Linked hand exile must honor the filter on the physical card in hand.
use crate::{flows::advance, forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

pub(super) const CHOOSE_INSTANT: TriggeredAbility =
    TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileFromHandLinked,
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            kinds: INSTANT_KIND,
            tokens: Some(false),
            ..SacrificeFilter::ANY
        },
        amount: AmountValue::Fixed(1),
        optional_skip: Some(0),
    }]);

#[test]
fn linked_exile_filters_the_hand_card_before_offering_a_private_choice() {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[CHOOSE_INSTANT],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let mut g = scenario(P);
    let [source, shock, split, sorcery, adventure] = [
        "Hill Giant",
        "Shock",
        "Thrash // Threat",
        "Divination",
        "Bonecrusher Giant",
    ]
    .map(|name| put(&mut g, P, name, Zone::Hand));
    let other = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, source, None);
    advance(&mut g, |game| {
        matches!(game.state.pending, Pending::EffectChoice { .. })
    });
    let choice = g.observe(P).effect_choice.unwrap();
    assert!(choice.optional);
    assert!(g.observe(Q).effect_choice.is_none());
    assert_eq!(choice.candidates, [shock, split].map(|id| g.object_ref(id)));
    for id in [other, sorcery, adventure] {
        let object = g.object_ref(id);
        reject(&mut g, Action::SelectResolutionExile { object });
    }
    let object = g.object_ref(split);
    branch(&mut g, Action::SelectResolutionExile { object });
    assert_eq!(g.object_view(split).zone, Zone::Exile);
    assert_eq!(g.observe(Q).linked_exile[0].exiled, g.object_ref(split));
}

#[test]
fn declining_optional_hand_exile_conceals_whether_an_instant_was_available() {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[CHOOSE_INSTANT],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let mut reference = None;
    for (name, eligible) in [("Shock", true), ("Divination", false)] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Hill Giant", Zone::Hand);
        let hidden = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, source, None);
        crate::passes(&mut g);
        crate::passes(&mut g);
        assert!(
            matches!(g.state.pending, Pending::EffectChoice { player: P, .. }),
            "{name}"
        );
        assert_eq!(
            g.observe(P).effect_choice.unwrap().candidates.len(),
            usize::from(eligible)
        );
        assert!(g.observe(Q).effect_choice.is_none());
        let before = serde_json::to_value(g.observe(Q)).unwrap();
        branch(&mut g, Action::DeclineEffectPayment);
        assert_eq!(g.object_view(hidden).zone, Zone::Hand);
        assert!(g.observe(Q).linked_exile.is_empty());
        let after = serde_json::to_value(g.observe(Q)).unwrap();
        let trace = (before, after);
        assert_eq!(&trace, reference.get_or_insert_with(|| trace.clone()));
    }
}
