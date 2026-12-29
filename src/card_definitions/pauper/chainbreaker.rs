pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    enters: Counters {
        minus_one: 2,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        one(TargetRule::CREATURE),
        &[Instruction::RemoveCountersOfKind {
            subject: Subject::Targets,
            kind: CounterKind::MinusOne,
            amount: AmountValue::Fixed(1),
        }],
    )],
    ..CardRules::EMPTY
};
