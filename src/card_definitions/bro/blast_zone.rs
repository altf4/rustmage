const CHARGE: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        tap: true,
        ..ActivationCost::mana(ManaCost::ZERO)
    },
    &[
        Instruction::ActivationXWithMinimum {
            symbols: 2,
            minimum: 0,
        },
        Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: AmountValue::ChosenX,
        },
    ],
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        CHARGE,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(3))
            },
            program: &[Instruction::DestroyManaValueExactly {
                kinds: u16::MAX,
                excluded: LAND_KIND,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Charge),
            }],
            ..CHARGE
        },
    ],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Charge, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
