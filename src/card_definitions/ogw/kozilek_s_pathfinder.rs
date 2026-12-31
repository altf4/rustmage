pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        one(TargetRule::CREATURE),
        &[Instruction::TargetsCannotBlockSourceThisTurn],
    )],
    ..CardRules::EMPTY
};
