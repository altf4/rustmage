pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::Subtype("Aura"),
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
