pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(2),
            filter: SacrificeFilter {
                kinds: 19,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
