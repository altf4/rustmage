// The transform condition reads actual declared attackers this turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::DeclaredAttackersThisTurn, 3),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::White])),
                &[Instruction::TransformSource],
            )
        },
    ],
    ..CardRules::EMPTY
};
