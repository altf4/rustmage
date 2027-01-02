pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::DOUBLE_STRIKE,
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Green])],
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
