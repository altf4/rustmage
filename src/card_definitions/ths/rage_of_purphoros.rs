pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(4),
            Instruction::ProhibitRegenerationThisTurn(Subject::Targets),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
