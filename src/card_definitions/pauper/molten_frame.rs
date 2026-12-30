pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::ARTIFACT,
            predicate: &TargetPredicate::Kinds(CREATURE_KIND),
        }),
        &[Instruction::DESTROY],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
