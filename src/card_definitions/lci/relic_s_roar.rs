// Add Dinosaur, artifact and creature while retaining the target's existing types.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                base: Some((4, 3)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    ),
    ..CardRules::EMPTY
};
