pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
        ))],
    ),
    ..CardRules::EMPTY
};
