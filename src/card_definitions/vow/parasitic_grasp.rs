pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Subtype("Human"),
        })),
        &[
            Instruction::Damage(3),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 1,
                colored: [0, 0, 2, 0, 0, 0],
            },
            x_symbols: 0,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            program: &[
                Instruction::Damage(3),
                Instruction::GainLife(PlayerSet::Controller, 3),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
