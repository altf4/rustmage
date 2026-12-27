pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(2))],
    }],
    ..CardRules::EMPTY
};
