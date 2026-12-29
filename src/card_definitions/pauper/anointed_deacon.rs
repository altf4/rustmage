pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Vampire"),
        }),
        program: &[
            Instruction::may(1),
            Instruction::grow(Subject::Targets, 2, 0),
        ],
    }],
    ..CardRules::EMPTY
};
