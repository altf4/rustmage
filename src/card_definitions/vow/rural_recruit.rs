pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(7806), 1)]),
    ],
    ..CardRules::EMPTY
};
