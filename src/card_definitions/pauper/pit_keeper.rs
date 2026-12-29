pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                4,
            ),
        },
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
