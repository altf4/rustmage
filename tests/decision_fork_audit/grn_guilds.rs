use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const LOOK: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard],
        }],
        ..opener(2, 2)
    };
    const DOUBLE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDraw],
        }],
        ..opener(2, 2)
    };
    const DRAW: CardRules = spell(&[Instruction::Draw(PlayerSet::Controller, 1)]);
    let mut t = Deal::new(&["Hill Giant", "Bear Cub", "Opt"])
        .rules("Hill Giant", &LOOK)
        .rules("Bear Cub", &DOUBLE)
        .rules("Opt", &DRAW)
        .top(&["Plains", "Shock", "Forest", "Island", "Mountain"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::MiracleReveal);
    assert_eq!(t.game().observe(P1).decision, "draw_replacement");
    assert!(t.game().observe(P1).library_selection.is_none());
    t.pick(|action| matches!(action, Action::ChooseDrawReplacement { .. }));
    for names in [
        &["Plains", "Shock", "Forest"][..],
        &["Island", "Mountain"][..],
    ] {
        assert_eq!(t.kind(), K::MiracleReveal);
        assert_eq!(t.game().observe(P1).decision, "library_selection");
        assert!(t.game().observe(P1).library_selection.is_none());
        let frame = t.game().observe(P0).library_selection.unwrap();
        assert_eq!(
            frame
                .remaining
                .iter()
                .map(|view| view.card)
                .collect::<Vec<_>>(),
            names.iter().map(|name| named(name)).collect::<Vec<_>>()
        );
        t.act(Action::SelectLibrary {
            card: frame.candidates[0].card,
        });
    }
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().state.players[P0.index()].cards_drawn_this_turn, 0);
}
