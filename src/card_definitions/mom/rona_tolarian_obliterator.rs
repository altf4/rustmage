pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamagedBySource,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomHandCardRemember(PlayerSet::EventPlayer),
            Instruction::MayDeployRememberedExileLandOrCastFree,
        ],
    }],
    ..CardRules::EMPTY
};
