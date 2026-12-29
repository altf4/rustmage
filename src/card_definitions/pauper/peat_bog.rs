pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Depletion, 2)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Depletion), 1)),
            ..ActivationCost::TAP
        },
        &[
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 2)),
            Instruction::SacrificeSourceWithoutCounter(CounterKind::Depletion),
        ],
    )],
    ..CardRules::EMPTY
};
