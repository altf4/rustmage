pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: true,
            },
            object(64),
        ])),
        &[Instruction::damage(2), Instruction::gain_life(2)],
    ),
    ..CardRules::EMPTY
};
