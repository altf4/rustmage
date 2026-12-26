// Direct typed behavior from the pinned Oracle and XMage sources.
const AMPLIFY: ReplacementSpec = ReplacementSpec::OtherControlledColorDamagePlus {
    color: ChoiceColor::Red,
    amount: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        replacement_effects: &[AMPLIFY],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(-2),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(2)],
        sorcery: true,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, AMPLIFY)],
    }],
    ..CardRules::EMPTY
};
