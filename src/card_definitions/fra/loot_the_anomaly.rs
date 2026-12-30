// Authored from pinned Oracle and official release notes; pinned XMage class unavailable.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(-2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceNegativePowerCombatDamage],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::THRESHOLD,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                })),
                ..ActivationCost::ZERO
            },
            &[Instruction::grow(Subject::Source, -2, 0)],
        )
    }],
    ..CardRules::EMPTY
};
