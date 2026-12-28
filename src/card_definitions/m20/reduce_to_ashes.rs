pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::damage(5), Instruction::ExileIfDiesThisTurn],
    ),
    ..CardRules::EMPTY
};
