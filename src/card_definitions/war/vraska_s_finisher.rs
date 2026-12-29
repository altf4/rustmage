// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
            predicate: &TargetPredicate::Damaged,
        }),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
