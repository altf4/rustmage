pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSourceByController],
    }],
    ..CardRules::EMPTY
};
