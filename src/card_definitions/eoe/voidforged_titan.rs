pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::VoidActive,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
