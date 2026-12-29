pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::EXILE, Instruction::DamageTargetController(2)],
    ),
    ..CardRules::EMPTY
};
