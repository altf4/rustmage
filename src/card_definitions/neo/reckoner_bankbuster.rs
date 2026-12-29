use rustmage_core::engine::replacements::TokenGroupView;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                remove: Some((Some(CounterKind::Charge), 1)),
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::draw(1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::CreateTokenBatch(&[
                    TokenGroupView {
                        token: Card::from_catalogue_id(5302),
                        amount: 1,
                        tapped: false,
                    },
                    TokenGroupView {
                        token: Card::from_catalogue_id(7491),
                        amount: 1,
                        tapped: false,
                    },
                ]),
            ],
        ),
        ActivatedAbility::crew::<3>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        fixed_entry_counters: &[(CounterKind::Charge, 3)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
