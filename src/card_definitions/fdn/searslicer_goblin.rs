pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::Attacked,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card(5324), 1)],
    )],
    ..CardRules::EMPTY
};
