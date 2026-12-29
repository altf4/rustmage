pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::controlled(1),
        )))],
    ),
    ..CardRules::EMPTY
};
