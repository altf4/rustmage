pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY],
    ),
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
