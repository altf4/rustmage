pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::Subtype("Vampire"),
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::grow(Subject::Targets, 2, 0),
        ],
    }],
    ..CardRules::EMPTY
};
