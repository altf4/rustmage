pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Wall"),
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
