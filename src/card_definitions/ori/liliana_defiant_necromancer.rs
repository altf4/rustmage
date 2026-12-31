// Direct typed behavior from the pinned Oracle and XMage sources.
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
            &[Instruction::discard_from(
                PlayerSet::Each,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::ManaValueExactly {
                base: &TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                    predicate: &TargetPredicate::Nonlegendary,
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            ],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Controller,
                factory: Card::from_catalogue_id(18871),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
