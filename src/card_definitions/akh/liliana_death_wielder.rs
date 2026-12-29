// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::HasCounter(CounterKind::MinusOne),
            }),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(
                CREATURE_KIND,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
