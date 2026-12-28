pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ReturnToHand,
            filter: SacrificeFilter::CREATURE,
        }),
        kicked_entry_counters: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
