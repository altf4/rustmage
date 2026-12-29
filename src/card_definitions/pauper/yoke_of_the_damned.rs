pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::CREATURE_DIES),
        &[Instruction::destroy_permanent(Subject::Attached)],
    )],

    ..CardRules::EMPTY
};
