pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::TappedCount(CountFilter::controlled(19))),
        )],
    ),
    ..CardRules::EMPTY
};
