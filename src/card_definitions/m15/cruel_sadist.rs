pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::mana_and_tap(ManaCost::BLACK)
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            one(TargetRule::CREATURE),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::PlusOne,
                },
                Instruction::damage_amount(AmountValue::PaidSourceCounterQuantity(
                    CounterKind::PlusOne,
                )),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
