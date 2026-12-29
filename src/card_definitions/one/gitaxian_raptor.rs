pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::ZERO
        },
        &[Instruction::grow(Subject::Source, 1, -1)],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
