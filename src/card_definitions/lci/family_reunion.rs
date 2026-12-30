pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Creatures you control get +1/+1 until end of turn.",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                1,
            )],
        ),
        SpellMode::untargeted(
            "Creatures you control gain hexproof until end of turn.",
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::HEXPROOF,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
