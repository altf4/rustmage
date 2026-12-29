pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
        program: &[Instruction::grow(Subject::Targets, 1, 0)],
    }],
    ..CardRules::EMPTY
};
