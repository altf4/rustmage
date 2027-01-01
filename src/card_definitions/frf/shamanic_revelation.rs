pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    }),
                    factor: 4,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
