pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayGenericX {
                maximum: Some(AmountValue::LifeGainedThisTurn),
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
        ],
    }],
    ..CardRules::EMPTY
};
