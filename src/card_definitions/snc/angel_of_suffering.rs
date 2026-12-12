// Typed implementation from the pinned Oracle and XMage sources.
const PREVENT_AND_MILL: ReplacementSpec =
    ReplacementSpec::PreventControllerDamageAndMill { factor: 2 };

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT_AND_MILL)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT_AND_MILL],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
