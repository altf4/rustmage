pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::ShuffleSourceAndCombatOpponents],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Blue, ChoiceColor::Blue],
            )),
            one(TargetRule::CREATURE),
            &[Instruction::RequireTargetBlockSource],
        ),
    ],
    ..CardRules::EMPTY
};
