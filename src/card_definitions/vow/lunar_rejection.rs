pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Wolf"),
            },
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Werewolf"),
            },
        ])),
        &[
            Instruction::ReturnToHand,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 3,
                colored: [0, 1, 0, 0, 0, 0],
            },
            x_symbols: 0,
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::ReturnToHand,
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
