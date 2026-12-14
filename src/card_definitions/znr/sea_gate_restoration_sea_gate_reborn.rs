pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::ControllerHandSize),
                    AmountValue::Fixed(1),
                ]),
            ),
            Instruction::NoMaximumHandSize,
        ],
    ),
    ..CardRules::EMPTY
};
