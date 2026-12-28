pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Damage(5)]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            kinds: 1 | 32,
            ..SacrificeFilter::ANY
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
