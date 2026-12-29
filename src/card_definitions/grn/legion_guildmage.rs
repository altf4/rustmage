pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red]))
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 3)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            one(TargetRule::OTHER_CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
