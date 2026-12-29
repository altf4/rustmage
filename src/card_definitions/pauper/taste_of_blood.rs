pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            object(PLANESWALKER_KIND),
        ])),
        &[Instruction::damage(1), Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};
