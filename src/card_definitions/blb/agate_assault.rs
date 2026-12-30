pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Agate Assault deals 4 damage to target creature. If that creature would die this turn, exile it instead.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(4), Instruction::ExileIfDiesThisTurn],
        },
        SpellMode {
            text: "Exile target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::EXILE],
        },
    ]),
    ..CardRules::EMPTY
};
