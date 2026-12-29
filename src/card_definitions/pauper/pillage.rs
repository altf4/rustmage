pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::DESTROY_WITHOUT_REGENERATION],
    ),
    ..CardRules::EMPTY
};
