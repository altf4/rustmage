pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Colors(colors::WHITE),
        }),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
