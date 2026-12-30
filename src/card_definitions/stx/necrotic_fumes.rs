pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::EXILE],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileControlled,
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
