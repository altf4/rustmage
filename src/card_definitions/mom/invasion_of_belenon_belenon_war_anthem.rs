pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 5,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(6073),
        1,
    )])],
    ..CardRules::EMPTY
};
