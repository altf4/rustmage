pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | 64)), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
