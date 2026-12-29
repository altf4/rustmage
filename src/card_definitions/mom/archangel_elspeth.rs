pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(6078), 1)],
        ),
        ActivatedAbility::loyalty(
            -2,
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
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::ReturnOwnedGraveyardNonlandPermanentsAtMost(3)],
        ),
    ],
    ..CardRules::EMPTY
};
