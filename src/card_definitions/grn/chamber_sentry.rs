pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::ZERO),
            one(TargetRule::Any),
            &[
                Instruction::ActivationXWithSourceCounters {
                    kind: CounterKind::PlusOne,
                },
                Instruction::damage_amount(AmountValue::ChosenX),
            ],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL)),
                &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            )
        },
    ],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpent,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
