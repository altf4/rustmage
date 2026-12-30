pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OptionalLifeForColoredPermanent(
            ChoiceColor::White,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Permanent,
                mask: colors::WHITE,
            },
            ordinal: None,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5318), 1)],
    )],
    ..CardRules::EMPTY
};
