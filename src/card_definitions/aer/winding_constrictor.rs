// Typed rules from the pinned Oracle and XMage sources.
const PERMANENT_COUNTERS: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::PermanentWithAnyKinds(CREATURE_KIND | ARTIFACT_KIND),
    kind: None,
    effects_only: false,
    factor: 1,
    add: 1,
};
const PLAYER_COUNTERS: ReplacementSpec = ReplacementSpec::AdditionalPlayerCounterOfEachKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PERMANENT_COUNTERS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, PLAYER_COUNTERS)],
        },
    ],
    ..CardRules::EMPTY
};
