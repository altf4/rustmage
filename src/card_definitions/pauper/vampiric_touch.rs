pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            object(PLANESWALKER_KIND),
        ])),
        &[Instruction::damage(2), Instruction::gain_life(2)],
    ),
    ..CardRules::EMPTY
};
