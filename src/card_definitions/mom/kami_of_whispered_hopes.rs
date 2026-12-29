// Directly authored from the pinned Oracle and XMage implementation.
const PLACE_COUNTERS: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::Permanent,
    kind: Some(CounterKind::PlusOne),
    factor: 1,
    add: 1,
    effects_only: false,
};
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(0, PLACE_COUNTERS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: STATIC,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::TapSourcePowerChoice { mask: colors::ALL },
    )])],
    ..CardRules::EMPTY
};
