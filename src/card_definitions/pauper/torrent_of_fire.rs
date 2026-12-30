pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::GreatestManaValue(CountFilter::controlled(0)),
        ))],
    ),
    ..CardRules::EMPTY
};
