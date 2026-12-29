pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(1))),
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(1))),
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
