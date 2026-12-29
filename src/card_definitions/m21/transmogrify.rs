pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ExileAllTargets,
            Instruction::DeployFirstCreatureFromTargetControllersLibrary,
        ],
    ),
    ..CardRules::EMPTY
};
