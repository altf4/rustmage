pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(1),
            Instruction::LoseLife(PlayerSet::TargetController, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
