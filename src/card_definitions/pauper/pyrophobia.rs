pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(3),
            Instruction::ProhibitBlocksWithSubtypeThisTurn("Coward"),
        ],
    ),
    ..CardRules::EMPTY
};
