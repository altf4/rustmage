pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLACK),
            one(TargetRule::PLAYER),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::GREEN),
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
