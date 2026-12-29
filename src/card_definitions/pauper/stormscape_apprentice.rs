pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLACK),
            one(TargetRule::PLAYER),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
