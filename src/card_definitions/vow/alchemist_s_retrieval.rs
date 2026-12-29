pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::YOURS
        })),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 1,
                colored: [0, 1, 0, 0, 0, 0],
            },
            x_symbols: 0,
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::RETURN_TO_HAND],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
