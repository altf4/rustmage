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
                ActivationCost::loyalty(2),
                &[Instruction::GainLife(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::grow_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    2,
                    2,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-9),
                one(TargetRule::CREATURE),
                &[Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Stat(StatValue::ControllerLife),
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
