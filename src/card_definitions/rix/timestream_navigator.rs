// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldBottomLibrary,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::HasCitysBlessing,
            minimum: 1,
        },
        cost: ActivationCost {
            tap: true,
            colored: [0, 2, 0, 0, 0, 0],
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::ExtraTurn {
            power_up_prohibited: false,
        }],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
