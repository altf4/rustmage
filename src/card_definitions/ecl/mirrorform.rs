// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::WithoutSubtype("Aura"),
        }),
        &[Instruction::CopyControlledNonlandsFromTarget],
    ),
    ..CardRules::EMPTY
};
