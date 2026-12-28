pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a planeswalker",
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 64,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                amount: AmountValue::ChosenX,
                maximum: None,
            }),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
        },
        SpellMode {
            text: "Remove loyalty",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 64,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::RemoveCountersOfKindScaled {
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
