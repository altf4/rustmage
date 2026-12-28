pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::IfTargetHasToxic { skip: 1 },
            Instruction::grow(Subject::Targets, 1, 1),
        ],
    }],
    ..CardRules::EMPTY
};
