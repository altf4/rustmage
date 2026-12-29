pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::CannotBeBlockedThisTurn(Subject::Targets),
        ],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
