pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSource],
    }],
    ..CardRules::EMPTY
};
