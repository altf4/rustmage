const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            program: &[
                Instruction::create_tokens(Card::from_catalogue_id(5271), 1),
                Instruction::If {
                    guard: StepGuard::OpponentControlsMoreCreatures,
                    skip: 1,
                },
                Instruction::put_counters(Subject::Source, CounterKind::Loyalty, 1),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(9843))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
