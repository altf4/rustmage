pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::PaidAdditionalCostCount,
                minimum: 1,
                skip: 2,
            },
            Instruction::Damage(4),
            Instruction::Skip(1),
            Instruction::Damage(2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 16,
                other: false,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        additional_mana_alternative: Some(generic(0)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
