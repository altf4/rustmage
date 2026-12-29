pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::CreatureDied,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::connive(Subject::Targets, 1)],
    }],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
