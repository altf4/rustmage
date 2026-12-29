pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: Some((3, 3)),
                keywords: Keywords::FLYING,
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
        )],
    ),
    ..CardRules::EMPTY
};
