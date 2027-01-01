pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 9),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::Count(CountFilter {
                subtype: Some("Island"),
                ..CountFilter::battlefield(CastRelation::Opponent, LAND_KIND)
            })),
        )],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacks,
            &[Instruction::ExileSourceUntilNextTurnAttackers { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedExilesAttacking],
        ),
    ],
    ..CardRules::EMPTY
};
