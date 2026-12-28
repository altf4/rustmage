pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 9),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyardCards(2),
            filter: SacrificeFilter::OTHER_CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
