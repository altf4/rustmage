// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        additional_mana_alternative: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
