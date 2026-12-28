pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(1)]),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
            subtype: Some("Mountain"),
            ..SacrificeFilter::LAND
        })),
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
