pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayGenericX {
                maximum: Some(AmountValue::LifeGainedThisTurn),
                skip: 1,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
        ],
    }],
    ..CardRules::EMPTY
};
