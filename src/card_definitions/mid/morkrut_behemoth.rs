pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                other: false,
                subtype: None,
                tokens: None,
                artifact_enchantment_or_token: false,
            },
        }),
        cost_alternatives: &[ManaCost {
            generic: 5,
            colored: [0, 0, 2, 0, 0, 0],
        }],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
