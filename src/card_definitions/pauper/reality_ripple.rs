pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::PhaseOut(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
