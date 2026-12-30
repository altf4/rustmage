pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                4,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
