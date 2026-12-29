pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Destroy, Instruction::lose_life(2)],
    ),
    ..CardRules::EMPTY
};
