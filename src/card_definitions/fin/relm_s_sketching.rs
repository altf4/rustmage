// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::copy_tokens(Subject::Targets, 1)],
    ),
    ..CardRules::EMPTY
};
