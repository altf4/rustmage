pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::PlayLandFromLibraryTop,
                StaticAbilityFragment::CastFromLibraryTop(CastFilter::ManaValueMinimum {
                    filter: &CastFilter::Any,
                    minimum: 4,
                }),
            ],
        },
    ],
    activated: &[ActivatedAbility::tap(&[Instruction::surveil(2)])],
    ..CardRules::EMPTY
};
