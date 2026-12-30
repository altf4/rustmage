pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
            ],
        },
        TriggeredAbility::attacks(&[Instruction::Mobilize {
            token: Card(5255),
            amount: AmountValue::Fixed(1),
        }]),
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Red],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
