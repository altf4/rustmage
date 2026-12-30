pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::WithoutSubtype("Human"),
        }),
        program: &[Instruction::cannot_be_blocked(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
