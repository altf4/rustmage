pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::NonlandEntriesThisTurn, 2),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
