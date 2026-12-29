pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Untap(Subject::Source)],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        prototype: Some(Card(6954)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
