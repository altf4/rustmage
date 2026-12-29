pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | PLANESWALKER_KIND)), &[Instruction::Destroy]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        additional_mana_alternative: Some(ManaCost {
            generic: 4,
            colored: [0; 6],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
