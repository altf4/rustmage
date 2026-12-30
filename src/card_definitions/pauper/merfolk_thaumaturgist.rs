pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::SwitchPowerToughnessUntilEndOfTurn(
            Subject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
