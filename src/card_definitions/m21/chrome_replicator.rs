pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::ControlledNonlandNontokenSharedName, 1),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::create_tokens(Card(9841), 1)],
    )],
    ..CardRules::EMPTY
};
