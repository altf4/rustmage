pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(1 | PLANESWALKER_KIND as u8),
            predicate: &TargetPredicate::Colors(1 | 2),
        }),
        &[Instruction::Damage(5)],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
