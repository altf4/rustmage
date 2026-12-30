pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: false,
        },
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(StatValue::LifeGainOccurredThisTurn, 2, 0),
        )],
    }],
    ..CardRules::EMPTY
};
