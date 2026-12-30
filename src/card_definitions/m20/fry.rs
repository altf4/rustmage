pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::WHITE | colors::BLUE),
        }),
        &[Instruction::damage(5)],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
