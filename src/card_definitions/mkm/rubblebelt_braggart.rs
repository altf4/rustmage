pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::SourceSuspected, 0),
            event: &TriggerCondition::SelfAttacks,
        },
        &[
            Instruction::may(1),
            Instruction::Suspect {
                subject: Subject::Source,
            },
        ],
    )],
    ..CardRules::EMPTY
};
