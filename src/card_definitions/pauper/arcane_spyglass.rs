pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::draw(1),
                Instruction::put_counters(Subject::Source, CounterKind::Charge, 1),
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 3)),
                ..ActivationCost::ZERO
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
