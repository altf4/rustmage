pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
            ),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControllerHandSize),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
