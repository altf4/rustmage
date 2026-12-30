pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(2),
            Instruction::prevent_blocking(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
