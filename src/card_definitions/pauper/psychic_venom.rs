pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedPermanentBecomesTapped,
        &[Instruction::damage_players(
            PlayerSet::EventObjectController,
            2,
        )],
    )],

    ..CardRules::EMPTY
};
