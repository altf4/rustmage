pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
