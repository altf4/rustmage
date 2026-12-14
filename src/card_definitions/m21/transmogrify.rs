pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ExileAllTargets,
            Instruction::DeployFirstCreatureFromTargetControllersLibrary,
        ],
    ),
    ..CardRules::EMPTY
};
