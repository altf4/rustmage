pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::ARTIFACT),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Charge,
            1,
        )],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Charge, 6)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
