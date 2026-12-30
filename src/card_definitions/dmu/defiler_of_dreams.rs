pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OptionalLifeForColoredPermanent(
            ChoiceColor::Blue,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Permanent,
                mask: colors::BLUE,
            },
            ordinal: None,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
