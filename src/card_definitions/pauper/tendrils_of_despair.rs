pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
