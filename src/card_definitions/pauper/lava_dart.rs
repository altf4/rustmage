pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(1)]),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
            subtype: Some("Mountain"),
            ..SacrificeFilter::LAND
        })),
        flashback_cost: Some(ManaCost::ZERO),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
