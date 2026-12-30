pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Spider"),
        }),
        program: &[Instruction::grow(Subject::Targets, 2, 2)],
    }],
    ..CardRules::EMPTY
};
