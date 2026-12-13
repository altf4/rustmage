const ANY: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    subtype: None,
    artifact_enchantment_or_token: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter { kinds: 1, ..ANY },
        }),
        additional_mana_alternative: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
