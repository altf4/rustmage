use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    optional_creatures_from_both_graveyards(audit);
}

fn optional_creatures_from_both_graveyards(audit: &mut Audit) {
    const DISCARD: CardRules = spell(&[Instruction::Discard(PlayerSet::Each, 1)]);
    const RETURN: CardRules = spell(&[Instruction::ChooseGraveyardReturnFromEitherUpTo(2)]);
    let mut t = Deal::new(&["Opt", "Consider", "Bear Cub"])
        .other(&["Grizzly Bears"])
        .rules("Opt", &DISCARD)
        .rules("Consider", &RETURN)
        .start(audit);
    t.resolve("Opt");
    let own = t.id("Bear Cub");
    let opponent = t.id("Grizzly Bears");
    t.act(Action::Discard { card: own });
    t.act(Action::Discard { card: opponent });
    t.resolve("Consider");
    assert_eq!(t.kind(), K::EffectChoice);
    let first = Action::SelectGraveyardReturn {
        object: t.game().object_ref(opponent),
    };
    t.act(first.clone());
    t.reject(first);
    assert_eq!(t.game().object_view(opponent).zone, Zone::Graveyard);
    t.act(Action::SelectGraveyardReturn {
        object: t.game().object_ref(own),
    });
    for id in [own, opponent] {
        let card = t.game().object_view(id);
        assert_eq!(card.zone, Zone::Battlefield);
        assert_eq!(card.controller, P0);
    }
}
