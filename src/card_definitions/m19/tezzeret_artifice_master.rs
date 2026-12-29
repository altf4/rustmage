pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::create_tokens(Card(5266), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[
                    Instruction::IfAmountAtLeast {
                        value: AmountValue::Stat(StatValue::Count(CountFilter::controlled(
                            ARTIFACT_KIND,
                        ))),
                        minimum: 3,
                        skip: 2,
                    },
                    Instruction::draw(2),
                    Instruction::Skip(1),
                    Instruction::draw(1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-9),
                &[Instruction::CreateEmblem(Card(11896))],
            )
        },
    ],
    ..CardRules::EMPTY
};
