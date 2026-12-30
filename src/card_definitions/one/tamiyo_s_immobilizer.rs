pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::TAP
        },
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
