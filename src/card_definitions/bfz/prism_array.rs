pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpentKind(CounterKind::Crystal),
        }],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Crystal), 1)),
                ..ActivationCost::ZERO
            },
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Blue,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Green,
                ],
            )),
            &[Instruction::scry(3)],
        ),
    ],
    ..CardRules::EMPTY
};
