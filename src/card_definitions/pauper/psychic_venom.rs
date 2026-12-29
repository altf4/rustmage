pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedPermanentBecomesTapped,
        &[Instruction::DamageEventObjectController(2)],
    )],

    ..CardRules::EMPTY
};
