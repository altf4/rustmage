// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::HasCitysBlessing, 1),
        origin: ActivationOrigin::BattlefieldBottomLibrary,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
            &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
        )
    }],
    ..CardRules::EMPTY
};
