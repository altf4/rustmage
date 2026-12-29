pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
        Instruction::may_discard(1, 1),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
