pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouAttack,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::Subtype("Goblin"),
        }),
        program: &[Instruction::grow(Subject::Targets, 1, 0)],
    }],
    ..CardRules::EMPTY
};
