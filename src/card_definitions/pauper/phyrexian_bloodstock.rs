pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Colors(1),
        }),
        program: &[Instruction::DESTROY_WITHOUT_REGENERATION],
    }],
    ..CardRules::EMPTY
};
