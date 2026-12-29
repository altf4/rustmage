// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::tap(&[
        Instruction::mill(PlayerSet::Controller, 1),
        Instruction::may_recover_milled(MilledFilter::Land),
        Instruction::IfAmountAtLeast {
            value: AmountValue::MilledSubtypeCount("Lesson"),
            minimum: 1,
            skip: 1,
        },
        Instruction::gain_life(2),
    ])],
    ..CardRules::EMPTY
};
