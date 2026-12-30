pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLASH.union(Keywords::DEFENDER),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[Instruction::grow(Subject::Targets, -4, 0)],
    }],
    ..CardRules::EMPTY
};
