pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(5241),
        amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::White)),
        tapped: false,
    }])],
    ..CardRules::EMPTY
};
