pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_LANDS, 6),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::create_tokens(Card(5288), 1)],
    )],
    ..CardRules::EMPTY
};
