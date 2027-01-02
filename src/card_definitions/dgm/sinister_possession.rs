pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedAttacksOrBlocks,
        &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
