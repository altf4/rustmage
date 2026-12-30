pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 6,
        x_symbols: 1,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card::from_catalogue_id(6073),
        amount: AmountValue::ChosenX,
        tapped: false,
    }])],
    ..CardRules::EMPTY
};
