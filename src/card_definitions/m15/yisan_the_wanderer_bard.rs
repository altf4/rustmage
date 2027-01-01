pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::SearchCreatureExactManaValueToBattlefield(
            AmountValue::SourceCounterQuantity(CounterKind::Verse),
        )],
    )],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::Verse, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
