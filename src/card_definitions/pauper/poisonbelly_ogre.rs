pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEnters {
            relation: CastRelation::Any,
            other: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::EventObjectController,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
