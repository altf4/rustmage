pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Sum(&[
            AmountValue::Fixed(2),
            AmountValue::Stat(StatValue::NamedCount {
                filter: CountFilter::in_your_graveyard(0),
                name: "Galvanic Bombardment",
            }),
        ]))],
    ),
    ..CardRules::EMPTY
};
