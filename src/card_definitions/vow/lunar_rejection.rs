pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Subtype("Wolf"),
            },
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Subtype("Werewolf"),
            },
        ])),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 3,
                colored: [0, 1, 0, 0, 0, 0],
            },
            x_symbols: 0,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
