pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(1 | PLANESWALKER_KIND as u8),
            predicate: &TargetPredicate::Colors(16 | 1),
        }),
        &[
            Instruction::Destroy,
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
