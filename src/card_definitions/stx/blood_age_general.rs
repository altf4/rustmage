pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                subtype: Some("Spirit"),
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            1,
            0,
        )],
    }],
    ..CardRules::EMPTY
};
