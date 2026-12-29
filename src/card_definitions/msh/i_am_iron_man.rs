// Direct typed whole-card behavior; complete frozen Oracle and pinned Java reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((4, 4)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
