pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::WithoutSubtype("Zombie"),
                },
                predicate: &TargetPredicate::WithoutSubtype("Werewolf"),
            },
            predicate: &TargetPredicate::WithoutSubtype("Vampire"),
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
