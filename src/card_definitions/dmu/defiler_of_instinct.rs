pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OptionalLifeForColoredPermanent(
            ChoiceColor::Red,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Permanent,
                mask: colors::RED,
            },
            ordinal: None,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
