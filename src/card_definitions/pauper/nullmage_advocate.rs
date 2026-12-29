pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::exactly(2, TargetRule::graveyard(0, TargetRelation::Opponent)),
            TargetSpec::one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        ]),
        program: &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
