pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Wish, 3)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Wish), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]))
        },
        &[Instruction::RevealLibraryTopPlayFreeElseExile],
    )],
    ..CardRules::EMPTY
};
