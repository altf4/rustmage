pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::damage_players(PlayerSet::Active, 1)],
    )],

    ..CardRules::EMPTY
};
