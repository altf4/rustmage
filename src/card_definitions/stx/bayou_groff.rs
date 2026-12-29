const ANY: SacrificeFilter = SacrificeFilter::ANY;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            kinds: CREATURE_KIND,
            ..ANY
        })),
        additional_mana_alternative: Some(generic(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
