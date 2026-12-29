pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPayScaled {
            amount: AmountValue::Stat(StatValue::GraveyardCards),
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
