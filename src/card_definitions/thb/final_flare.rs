pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(5)]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            kinds: 1 | 32,
            ..SacrificeFilter::ANY
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
