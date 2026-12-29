pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Deal 3 damage to each creature and planeswalker",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(3),
            )],
        ),
        SpellMode::untargeted(
            "Destroy artifacts with mana value 3 or less",
            &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    max_mana: 3,
                    ..BattlefieldFilter::ARTIFACT
                }]),
                BattlefieldGroupEffect::Destroy,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
