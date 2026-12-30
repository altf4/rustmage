pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Draw two cards and lose 2 life",
            &[Instruction::draw(2), Instruction::lose_life(2)],
        ),
        SpellMode::untargeted(
            "Give opposing creatures -1/-1",
            &[Instruction::grow_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                -1,
                -1,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
