pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Tap,
            Instruction::PreventDamageFromTargetsThisTurn { combat_only: true },
            Instruction::PreventControllerUntaps {
                subject: Subject::Targets,
                steps: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
