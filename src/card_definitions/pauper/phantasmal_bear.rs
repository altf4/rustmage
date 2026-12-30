pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        },
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};
