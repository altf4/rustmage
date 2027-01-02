pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card::from_catalogue_id(5318),
        amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::White)),
        tapped: false,
    }])],
    ..CardRules::EMPTY
};
