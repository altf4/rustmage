pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DESTROY, Instruction::lose_life(2)],
    ),
    ..CardRules::EMPTY
};
