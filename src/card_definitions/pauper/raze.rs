pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(2)), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
