pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Ruinous Rampage deals 3 damage to each opponent.",
            &[Instruction::damage_players(PlayerSet::Opponent, 3)],
        ),
        SpellMode::untargeted(
            "Exile all artifacts with mana value 3 or less.",
            &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    max_mana: 3,
                    ..BattlefieldFilter::ARTIFACT
                }]),
                BattlefieldGroupEffect::Exile,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
