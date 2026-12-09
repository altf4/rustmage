pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ReturnToHand, Instruction::Surveil(2)],
    ),
    extras: &CardExtras {
        target_cost_reduction: Some(&TargetSpellReduction {
            rule: TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Attacking,
            },
            discount: ManaCost {
                colored: [0; 6],
                generic: 2,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
