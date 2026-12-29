pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ENCHANTMENT_KIND),
            predicate: &TargetPredicate::Subtype("Saga"),
        }),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Lore,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
