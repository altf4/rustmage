pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[
        TriggeredAbility::EXPLOIT,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::create_tokens(Card::from_catalogue_id(5258), 2)],
        ),
    ],
    ..CardRules::EMPTY
};
