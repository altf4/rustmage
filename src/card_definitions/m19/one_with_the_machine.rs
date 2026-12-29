pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::GreatestManaValue(CountFilter::controlled(
                ARTIFACT_KIND,
            ))),
        )],
    ),
    ..CardRules::EMPTY
};
