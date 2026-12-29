const CONTROLLED_TOKEN: StatValue = StatValue::Tokens(CountFilter::controlled(0));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(CONTROLLED_TOKEN, 1),
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 2, 0)],
    }],
    ..CardRules::EMPTY
};
