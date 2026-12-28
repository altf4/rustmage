// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(2),
            filter: SacrificeFilter {
                kinds: 1 | 2,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
