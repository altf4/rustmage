pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Deal 5 damage to each creature and each planeswalker.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(5),
            )],
        ),
        SpellMode::untargeted(
            "Create three Devils that gain haste until end of turn.",
            &[Instruction::CreateTokensWithTemporaryKeywords {
                token: Card(7236),
                amount: AmountValue::Fixed(3),
                keywords: Keywords::HASTE,
            }],
        ),
    ]),
    ..CardRules::EMPTY
};
