pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::AnimateTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                base: Some((4, 4)),
                keywords: Keywords::REACH.union(Keywords::HASTE),
                duration: AnimationDuration::EndOfTurn,
            }),
            Instruction::RequireTargetsBlocked { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
