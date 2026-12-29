pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            }),
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        program: &[Instruction::grow(Subject::Targets, 2, 2)],
    }],
    ..CardRules::EMPTY
};
