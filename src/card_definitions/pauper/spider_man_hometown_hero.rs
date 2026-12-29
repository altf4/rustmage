pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        program: &[Instruction::cannot_be_blocked(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
