pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamagedBySource,
        &[
            Instruction::ExileRandomHandCardRemember(PlayerSet::EventPlayer),
            Instruction::MayDeployRememberedExileLandOrCastFree,
        ],
    )],
    ..CardRules::EMPTY
};
