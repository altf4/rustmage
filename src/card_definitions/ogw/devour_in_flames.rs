pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::damage(5)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ReturnLands(1),
            filter: SacrificeFilter::LAND,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
