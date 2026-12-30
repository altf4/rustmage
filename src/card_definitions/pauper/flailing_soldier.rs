pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::BattlefieldAnyPlayer,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(1)),
                &[Instruction::grow(Subject::Source, 1, 1)],
            )
        },
        ActivatedAbility {
            origin: ActivationOrigin::BattlefieldAnyPlayer,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(1)),
                &[Instruction::grow(Subject::Source, -1, -1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
