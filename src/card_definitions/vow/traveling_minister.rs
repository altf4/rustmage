pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::gain_life(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
