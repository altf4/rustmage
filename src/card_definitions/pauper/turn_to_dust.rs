pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::Subtype("Equipment"),
        }),
        &[
            Instruction::Destroy,
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 0, 1, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
