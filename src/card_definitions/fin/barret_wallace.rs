pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[Instruction::DamagePlayers(
            PlayerSet::EventPlayer,
            AmountValue::EquippedCreaturesYouControl,
        )],
    )],
    ..CardRules::EMPTY
};
