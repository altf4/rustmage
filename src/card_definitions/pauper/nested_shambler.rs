pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(5304),
        amount: AmountValue::DeathEventPower,
        tapped: true,
    }])],
    ..CardRules::EMPTY
};
