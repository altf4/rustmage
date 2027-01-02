use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const EMPTY: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDrawAndLoseOneLifeWithEmptyHand],
        }],
        ..opener(2, 1)
    };
    const REDIRECT: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ReplaceOpponentDrawExceptFirstWithOwnDraw],
        }],
        ..opener(3, 1)
    };
    const DOUBLE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDraw],
        }],
        ..opener(2, 4)
    };
    const FILLER: CardRules = opener(2, 2);
    const DRAW: CardRules = spell(&[Instruction::draw(1)]);
    let mut t = Deal::new(&[
        "Hill Giant",
        "Bear Cub",
        "Opt",
        "Grizzly Bears",
        "Grizzly Bears",
        "Grizzly Bears",
    ])
    .other(&["Bear Cub", "Bear Cub", "Llanowar Elves"])
    .rules("Hill Giant", &EMPTY)
    .rules("Bear Cub", &REDIRECT)
    .rules("Grizzly Bears", &FILLER)
    .rules("Llanowar Elves", &DOUBLE)
    .rules("Opt", &DRAW)
    .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::MiracleReveal);
    t.pick(|a| matches!(a, Action::ChooseEmptyHandDrawReplacement { .. }));
    for child in 0..2 {
        // Each sibling starts with both opposing sources available. On
        // redirection, the new drawer orders their own pending effects.
        assert_eq!(t.game().actor(), Some(P0));
        let order = t.game().observe(P0).draw_replacement.unwrap();
        assert_eq!(order.redirect_sources.len(), 2);
        assert!(order.empty_hand_sources.is_empty());
        t.act(Action::ChooseDrawRedirect {
            source: order.redirect_sources[child],
        });
        assert_eq!(t.game().actor(), Some(P1));
        let order = t.game().observe(P1).draw_replacement.unwrap();
        assert_eq!(order.redirect_sources.len(), 1);
        assert_eq!(order.doubling_sources.len(), 1);
        t.pick(|a| matches!(a, Action::ChooseDrawRedirect { .. }));
        assert_eq!(
            t.game().state.players[1].cards_drawn_this_turn,
            2 * (child as u64 + 1)
        );
    }
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().state.players[0].life, 19);
    assert_eq!(t.game().state.players[0].cards_drawn_this_turn, 0);
}
