pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HASTE,
        }],
    }],
    ..CardRules::EMPTY
};
