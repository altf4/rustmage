pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::mill(PlayerSet::Controller, 3)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureCardsEnterYourGraveyardFromLibrary,
            &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
