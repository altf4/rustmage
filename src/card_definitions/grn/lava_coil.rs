pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Damage(4), Instruction::ExileIfDiesThisTurn],
    ),

    ..CardRules::EMPTY
};
