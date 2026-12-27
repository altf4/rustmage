pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(2),
            Instruction::PreventTargetsBlockingThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
