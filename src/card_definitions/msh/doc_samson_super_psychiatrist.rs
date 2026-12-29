// Direct complete typed Oracle implementation using the shared counter core.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::CountersPlacedByController,
        )],
    }],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::TapSourcePowerChoice { mask: colors::ALL },
    )])],
    ..CardRules::EMPTY
};
