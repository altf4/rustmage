// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(9837), 1)]),
        TriggeredAbility::untargeted(TriggerCondition::YOUR_UPKEEP, &[Instruction::lose_life(2)]),
    ],
    ..CardRules::EMPTY
};
