pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Creature,
                        predicate: &TargetPredicate::WithoutSubtype("Angel"),
                    },
                    predicate: &TargetPredicate::WithoutSubtype("Demon"),
                },
                predicate: &TargetPredicate::WithoutSubtype("Devil"),
            },
            predicate: &TargetPredicate::WithoutSubtype("Dragon"),
        }),
        &[Instruction::Destroy],
    ),

    ..CardRules::EMPTY
};
