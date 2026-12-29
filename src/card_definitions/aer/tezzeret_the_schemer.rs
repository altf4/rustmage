// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::create_tokens(
                    Card::from_catalogue_id(17720),
                    1,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::CREATURE),
                &[Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(
                        ARTIFACT_KIND,
                    ))),
                    power: 1,
                    toughness: -1,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(17721))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
