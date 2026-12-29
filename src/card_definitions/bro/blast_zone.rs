const CHARGE: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        mana_component: true,
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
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
    sorcery: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        CHARGE,
        ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                tap: true,
                sacrifice: true,
                generic: 3,
                ..ActivationCost::ZERO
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
