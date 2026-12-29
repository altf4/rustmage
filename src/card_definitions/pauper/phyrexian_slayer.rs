pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlockedByCreatureWithColor(ChoiceColor::White),
        &[Instruction::DestroyEventPermanentWithoutRegeneration],
    )],
    ..CardRules::EMPTY
};
