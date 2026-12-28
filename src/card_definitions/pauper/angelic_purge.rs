pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | 16 | 32)), &[Instruction::Exile]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::ANY)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
