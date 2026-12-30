// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(12307),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::DamageDivided {
                    total: AmountValue::ChosenX,
                    remember_creatures: true,
                },
                Instruction::PreventDamagedCreaturesBlockingThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
