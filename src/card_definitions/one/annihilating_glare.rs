pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        additional_mana_alternative: Some(generic(4)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
