pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
            predicate: &TargetPredicate::Damaged,
        }),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
