pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EnlistBonus,
            &[Instruction::ResolveEnlistBonus],
        ),
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5318), 1)]),
    ],
    ..CardRules::EMPTY
};
