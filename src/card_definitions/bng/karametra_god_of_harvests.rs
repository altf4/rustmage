pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::GREEN | colors::WHITE,
            minimum: 7,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Forest"),
                    SearchFilter::Subtype("Plains"),
                ]),
                1,
                true,
            )),
        ],
    )],
    ..CardRules::EMPTY
};
