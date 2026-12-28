pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::damage(4), Instruction::ExileIfDiesThisTurn],
    ),

    ..CardRules::EMPTY
};
