pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(1, TargetRule::CREATURE),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::CREATURE),
                &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-8),
                &[Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card(5332),
                    amount: AmountValue::Stat(StatValue::ControllerLife),
                    tapped: false,
                }],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
