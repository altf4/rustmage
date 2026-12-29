pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::Damaged,
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
