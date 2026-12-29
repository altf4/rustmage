pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::HasCitysBlessing, 1),
            ..ActivatedAbility::untargeted(
                ActivationCost::TAP.with_self_sacrifice(),
                &[Instruction::gain_life(3), Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
