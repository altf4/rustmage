pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(
            AmountValue::GreatestPermanentPower {
                filter: BattlefieldFilter {
                    subtype: Some("Dinosaur"),
                    ..BattlefieldFilter::YOUR_CREATURE
                },
                minimum: 2,
            },
        )],
    ),
    ..CardRules::EMPTY
};
