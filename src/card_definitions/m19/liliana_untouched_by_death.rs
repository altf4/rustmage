// Direct typed behavior from the paired Oracle and pinned XMage sources.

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
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MilledSubtypeCount("Zombie"),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::lose_and_gain_life(2),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::CREATURE),
            &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Zombie"),
                    ..CountFilter::controlled(0)
                })),
                power: -1,
                toughness: -1,
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::GrantOwnGraveyardSpellSubtypeCastThisTurn(
                "Zombie",
            )],
        ),
    ],
    ..CardRules::EMPTY
};
