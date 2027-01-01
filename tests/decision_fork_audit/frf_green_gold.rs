use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const RETURN: CardRules = spell(&[
        Instruction::mill(PlayerSet::Controller, 4),
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnGraveyardTypesToHand(CREATURE_KIND | LAND_KIND),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(2),
            optional_skip: None,
        },
    ]);
    let mut t = Deal::new(&["Opt"])
        .top(&["Grizzly Bears", "Bear Cub", "Mountain", "Island"])
        .rules("Opt", &RETURN)
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    let [bear, cub, land] =
        ["Grizzly Bears", "Bear Cub", "Mountain"].map(|name| t.game().object_ref(t.id(name)));
    let first = Action::SelectGraveyardReturn { object: bear };
    t.act(first.clone());
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().object_view(bear.card).zone, Zone::Graveyard);
    t.reject(first);
    t.reject(Action::SelectGraveyardReturn { object: cub });
    t.reject(Action::FinishGraveyardReturn);
    t.act(Action::SelectGraveyardReturn { object: land });
    assert_eq!(t.kind(), K::Priority);
    for object in [bear, land] {
        assert_eq!(t.game().object_view(object.card).zone, Zone::Hand);
    }
}
