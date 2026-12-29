pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsLeaveGraveyard(1),
        &[Instruction::create_tokens(Card::from_catalogue_id(5276), 1)],
    )],
    ..CardRules::EMPTY
};
