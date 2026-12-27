pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: true,
            },
            object(64),
        ])),
        &[Instruction::Damage(5)],
    ),
    ..CardRules::EMPTY
};
