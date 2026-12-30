pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(2))]),
        TriggeredAbility::attacks(&[
            Instruction::lose_life(1),
            Instruction::create_tokens(Card(5296), 1),
        ]),
    ],
    ..CardRules::EMPTY
};
