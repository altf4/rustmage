pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutSubtype("Elf"),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
