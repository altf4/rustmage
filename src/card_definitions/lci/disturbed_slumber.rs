pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                    base: Some((4, 4)),
                    keywords: Keywords::REACH.union(Keywords::HASTE),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
            Instruction::RequireTargetsBlocked { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
