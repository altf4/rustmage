pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(8)],
    }],
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(3)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Opponent,
                spells_only: false,
            },
            &[Instruction::gain_life(3)],
        ),
    ],
    ..CardRules::EMPTY
};
