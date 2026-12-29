pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter::controlled(LAND_KIND)),
        ))],
    ),
    ..CardRules::EMPTY
};
