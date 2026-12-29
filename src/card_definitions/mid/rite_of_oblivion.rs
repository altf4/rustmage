pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::NONLAND_PERMANENT), &[Instruction::EXILE]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 2,
            colored: [1, 0, 1, 0, 0, 0],
        }),
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            nonland: true,
            ..SacrificeFilter::ANY
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
