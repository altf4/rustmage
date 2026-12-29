pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::TappedCount(CountFilter::controlled(
                CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
            ))),
        )],
    ),
    ..CardRules::EMPTY
};
