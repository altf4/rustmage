pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::TAP
        },
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Charge, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
