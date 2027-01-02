pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastFromOwnHand,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5237), 1),
            Instruction::CHOOSE_CREATURE_TOKEN,
            Instruction::CreateCopyOfRememberedPermanent,
        ],
    )],
    ..CardRules::EMPTY
};
