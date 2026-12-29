pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Draw four cards.", &[Instruction::draw(4)]),
        SpellMode::untargeted(
            "Splatter Technique deals 4 damage to each creature and planeswalker.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(4),
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
