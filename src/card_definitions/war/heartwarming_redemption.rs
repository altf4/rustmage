pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
            ),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControllerHandSize),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
