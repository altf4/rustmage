// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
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
                ActivationCost::mana_and_tap(generic(5)),
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
