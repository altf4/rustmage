pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTop(
                CastFilter::Artifact,
            )],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::tap_mana(
                ManaRecipients::Controlled(ARTIFACT_KIND),
                ManaProduction::Tagged {
                    production: &ManaProduction::colored(ChoiceColor::Blue, 1),
                    quality: &ManaQuality::restricted(ManaRestriction::CastFromNonhand),
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
