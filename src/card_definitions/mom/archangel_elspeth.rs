pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::create_tokens(Card::from_catalogue_id(6078), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::CREATURE),
                &[
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                    Instruction::AddCreatureTypes {
                        subject: Subject::Targets,
                        types: &["Angel"],
                    },
                    Instruction::GrantKeywordsForIncarnation {
                        subject: Subject::Targets,
                        keywords: Keywords::FLYING,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-6),
                &[Instruction::ReturnOwnedGraveyardNonlandPermanentsAtMost(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
