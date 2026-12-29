pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[Instruction::AnimateTargets(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            base: Some((3, 3)),
            keywords: Keywords::FLYING,
            duration: AnimationDuration::EndOfTurn,
        })],
    ),
    ..CardRules::EMPTY
};
