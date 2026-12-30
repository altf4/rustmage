// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            &[Instruction::DestroyRandomCreatureThatAttackedThisTurn],
        ),
    ],
    ..CardRules::EMPTY
};
