pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE
                        .union(Keywords::VIGILANCE)
                        .union(Keywords::LIFELINK),
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::PutControlledPermanentCounterBatch {
                all: &[(
                    ControlledPermanentFilter {
                        all_kinds: CREATURE_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    1,
                )],
                other: &[(
                    ControlledPermanentFilter {
                        all_kinds: PLANESWALKER_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    1,
                )],
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(19453))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
