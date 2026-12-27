use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    revealed_exact_library_play(audit);
}

fn revealed_exact_library_play(audit: &mut Audit) {
    const REVEAL: CardRules = spell(&[Instruction::RevealLibraryTopPlayFreeElseExile]);
    for play in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &REVEAL)
            .top(&["Island", "Mountain"])
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::ResolutionCasts);
        let card = t.game().observe(P0).library_cast_look.unwrap().cards[0].id;
        let revealed = t.game().observe(P1).library_cast_look.unwrap();
        assert!(revealed.public);
        assert_eq!(revealed.cards[0].reference, t.game().object_ref(card));
        if play {
            t.act(Action::PlayLand { card });
            assert_eq!(t.game().object_view(card).zone, Zone::Battlefield);
        } else {
            t.act(Action::FinishResolutionCasts);
            assert_eq!(t.game().object_view(card).zone, Zone::Exile);
        }
    }
}
