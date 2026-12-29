pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventDamageFromTargetsThisTurn { combat_only: true },
            Instruction::PreventControllerUntaps {
                subject: Subject::Targets,
                steps: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
