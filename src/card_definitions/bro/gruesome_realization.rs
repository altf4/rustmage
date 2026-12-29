pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw two cards and lose 2 life",
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(2), Instruction::lose_life(2)],
        },
        SpellMode {
            text: "Give opposing creatures -1/-1",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                -1,
                -1,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
