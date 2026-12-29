pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::IfTargetKinds {
                group: 0,
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                skip: 2,
            },
            Instruction::Damage(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(1),
            ])),
            Instruction::Skip(1),
            Instruction::Damage(AmountValue::ChosenX),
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
                bearer_kinds: PLANESWALKER_KIND,
            },
            filter: SacrificeFilter {
                kinds: PLANESWALKER_KIND,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
