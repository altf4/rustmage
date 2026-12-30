pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledTypeTargetedByInstantSorcery(&[
            CreatureType::printed("Wolf"),
            CreatureType::printed("Werewolf"),
        ]),
        &[Instruction::create_tokens(Card::from_catalogue_id(5412), 1)],
    )],
    ..CardRules::EMPTY
};
