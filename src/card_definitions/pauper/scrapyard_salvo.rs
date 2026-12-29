pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            object(PLANESWALKER_KIND),
        ])),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::in_your_graveyard(16),
        )))],
    ),
    ..CardRules::EMPTY
};
