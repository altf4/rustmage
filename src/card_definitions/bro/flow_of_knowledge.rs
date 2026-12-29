pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(2)
                })),
            ),
            Instruction::discard(2),
        ],
    ),

    ..CardRules::EMPTY
};
