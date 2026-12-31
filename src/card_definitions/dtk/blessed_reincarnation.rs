pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            ..ObjectTarget::OPPONENTS
        })),
        &[
            Instruction::EXILE,
            Instruction::DeployFirstCreatureFromTargetControllersLibrary,
        ],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
