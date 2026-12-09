pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | 64)), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1 | 16,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        additional_mana_alternative: Some(ManaCost {
            generic: 4,
            colored: [0; 6],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
