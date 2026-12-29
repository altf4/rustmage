pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[Instruction::GrantCreatureEntryCountersThisTurn(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
            },
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::Grouped {
                    base: &TargetRule::YOUR_CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                }),
            ]),
            &[Instruction::MoveCounterBetweenTargets {
                from: 0,
                to: 1,
                kind: CounterKind::PlusOne,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
