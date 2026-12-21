pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureAttacksYouOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::EventObjectController, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
