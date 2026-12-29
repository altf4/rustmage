pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        },
        &[Instruction::damage_players(
            PlayerSet::RelatedStackController,
            3,
        )],
    )],
    ..CardRules::EMPTY
};
