pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::surveil(1)]),
        TriggeredAbility::attacks(&[Instruction::Mobilize {
            token: Card(5255),
            amount: AmountValue::Fixed(1),
        }]),
    ],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
