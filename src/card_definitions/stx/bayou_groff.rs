const ANY: SacrificeFilter = SacrificeFilter::ANY;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            kinds: 1,
            ..ANY
        })),
        additional_mana_alternative: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
