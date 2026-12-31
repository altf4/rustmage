use super::*;

#[test]
fn the_revealed_face_survives_both_choices_and_reconstruction() {
    const COPY: CardRules = spell(&[
        Instruction::RevealTopIfCreature { skip: 2 },
        Instruction::may(1),
        Instruction::CopyRevealedTopToOtherCreaturesUntilEnd,
        Instruction::MayBottomRevealedTop,
    ]);
    const DEPLOY: CardRules = spell(&[Instruction::RevealTopMayDeployPermanent { maximum: 3 }]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Grizzly Bears", "Opt", "Divination"])
        .rules("Opt", &COPY)
        .rules("Divination", &DEPLOY)
        .top(&["Hill Giant", "Island"])
        .start(&mut audit);
    t.resolve("Grizzly Bears");
    let creature = t.id("Grizzly Bears");
    t.resolve("Opt");
    t.act(Action::ChooseOptional { accept: true });
    let card = *t.game().state.players[0].library.last().unwrap();
    t.act(Action::OrderLibraryBottom { card });
    assert_eq!(t.game().stats(creature).power, 3);
    t.resolve("Divination");
    let card = *t.game().state.players[0].library.last().unwrap();
    t.act(Action::SelectLibrary { card });
    t.act(Action::FinishLibrarySelection);
    assert_eq!(t.game().object_view(card).zone, Zone::Battlefield);
    assert_eq!(t.game().object_view(card).card, named("Island"));
    audit.check(&[K::EffectOptional, K::EffectLibrarySelection]);
}
