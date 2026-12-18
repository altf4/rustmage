pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::PowerAtMostX {
            base: &TargetRule::Creature,
            x: None,
        }),
        program: &[
            Instruction::ActivationX,
            Instruction::Tap,
            Instruction::PreventTargetControllerUntapWhileSourceTapped,
        ],
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
