pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::opposing_permanent(0),
            predicate: &TargetPredicate::Token,
        }),
        program: &[Instruction::DESTROY],
    }],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
