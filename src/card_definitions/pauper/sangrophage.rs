pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayControllerLife { amount: 2, skip: 2 },
            Instruction::LoseLife(PlayerSet::Controller, 2),
            Instruction::Skip(1),
            Instruction::TapSource,
        ],
    }],
    ..CardRules::EMPTY
};
