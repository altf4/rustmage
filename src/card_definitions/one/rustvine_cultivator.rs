pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::tap(&[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )]),
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Oil), 1)),
                ..ActivationCost::TAP
            },
            one(TargetRule::LAND),
            &[Instruction::Untap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
