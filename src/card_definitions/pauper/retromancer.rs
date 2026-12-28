pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(
            PlayerSet::RelatedStackController,
            3,
        )],
    }],
    ..CardRules::EMPTY
};
