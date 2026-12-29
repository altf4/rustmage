pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a planeswalker",
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::in_your_graveyard(PLANESWALKER_KIND),
                amount: AmountValue::ChosenX,
                maximum: None,
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
        SpellMode {
            text: "Remove loyalty",
            targets: one(TargetRule::opposing_permanent(PLANESWALKER_KIND)),
            program: &[Instruction::RemoveCountersOfKind {
                subject: Subject::Targets,
                kind: CounterKind::Loyalty,
                amount: AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            }],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
