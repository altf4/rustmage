pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 3)),
                Instruction::ExileTopChoosePlay {
                    amount: AmountValue::Fixed(3),
                    next_turn: false,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::copy_tokens_with(
                Subject::Targets,
                1,
                CopyExceptions::HASTE_AND_SACRIFICE,
            )],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::up_to(8, TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::DamageDivided {
                total: AmountValue::Fixed(8),
                remember_creatures: false,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
