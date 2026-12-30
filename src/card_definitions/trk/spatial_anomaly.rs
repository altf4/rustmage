// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
                .with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[
                Instruction::damage(2),
                Instruction::create_tapped_tokens(Card(6009), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
