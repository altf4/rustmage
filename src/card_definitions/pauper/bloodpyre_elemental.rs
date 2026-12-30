pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::ZERO.with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::damage(4)],
        )
    }],
    ..CardRules::EMPTY
};
