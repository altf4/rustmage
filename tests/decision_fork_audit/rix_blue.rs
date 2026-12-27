use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const PAY: CardRules = spell(&[
        Instruction::MayPayManaPlusX {
            cost: ManaCost {
                colored: [1, 2, 0, 0, 0, 0],
                generic: 0,
            },
            skip: 1,
        },
        Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
    ]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &PAY).start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::ResolutionX);
    t.act(Action::ChooseX { value: 3 });
    assert_eq!(t.kind(), K::ResolutionMana);
    t.pick(|action| matches!(action, Action::PayResolutionMana { .. }));
    assert_eq!(t.game().state.players[P0.index()].life, 23);
}
