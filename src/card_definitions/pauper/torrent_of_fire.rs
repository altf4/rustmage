pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage(AmountValue::Stat(
            StatValue::GreatestManaValue(CountFilter::controlled(0)),
        ))],
    ),
    ..CardRules::EMPTY
};
