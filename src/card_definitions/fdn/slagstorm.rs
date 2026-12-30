pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Slagstorm deals 3 damage to each creature.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES,
                AmountValue::Fixed(3),
            )],
        ),
        SpellMode::untargeted(
            "Slagstorm deals 3 damage to each player.",
            &[Instruction::damage_players(PlayerSet::Each, 3)],
        ),
    ]),
    ..CardRules::EMPTY
};
