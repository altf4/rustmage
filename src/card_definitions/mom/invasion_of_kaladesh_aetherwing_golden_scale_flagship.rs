pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 4,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5266),
        1,
    )])],
    ..CardRules::EMPTY
};
