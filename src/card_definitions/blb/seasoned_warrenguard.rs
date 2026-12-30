const CONTROLLED_TOKEN: StatValue = StatValue::Tokens(CountFilter::controlled(0));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::at_least(CONTROLLED_TOKEN, 1),
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    ..CardRules::EMPTY
};
