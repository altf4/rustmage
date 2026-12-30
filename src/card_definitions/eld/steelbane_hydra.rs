pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
        },
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
