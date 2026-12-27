pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CannotBeBlockedThisTurn(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
