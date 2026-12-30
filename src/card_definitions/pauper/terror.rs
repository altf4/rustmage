pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutColors(colors::BLACK),
            },
            predicate: &TargetPredicate::WithoutKinds(ARTIFACT_KIND),
        }),
        &[Instruction::DESTROY_WITHOUT_REGENERATION],
    ),
    ..CardRules::EMPTY
};
