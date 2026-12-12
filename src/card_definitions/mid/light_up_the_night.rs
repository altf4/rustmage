pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::IfTargetCardKinds {
                group: 0,
                kinds: 65,
                skip: 2,
            },
            Instruction::DamageScaled(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(1),
            ])),
            Instruction::Skip(1),
            Instruction::DamageScaled(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::RemoveChosenXPermanentCounters {
                amount: None,
                kind: CounterKind::Loyalty,
                bearer_kinds: 64,
            },
            filter: SacrificeFilter {
                kinds: 64,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                other: false,
                subtype: None,
                tokens: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
