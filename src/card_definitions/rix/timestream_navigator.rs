// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldBottomLibrary,
        guard: ActivationGuard::at_least(StatValue::HasCitysBlessing, 1),
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]))
        },
        program: &[Instruction::ExtraTurn {
            power_up_prohibited: false,
        }],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
