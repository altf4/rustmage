pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -1, -1)],
    }],
    ..CardRules::EMPTY
};
