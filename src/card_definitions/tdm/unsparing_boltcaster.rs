// Directly authored from the complete pinned Oracle and XMage live damaged-creature target.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::Damaged,
        }),
        program: &[Instruction::damage(5)],
    }],
    ..CardRules::EMPTY
};
