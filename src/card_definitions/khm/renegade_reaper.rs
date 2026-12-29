pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 4),
        Instruction::IfAmountAtLeast {
            value: AmountValue::MilledSubtypeCount("Angel"),
            minimum: 1,
            skip: 1,
        },
        Instruction::gain_life(4),
    ])],
    ..CardRules::EMPTY
};
