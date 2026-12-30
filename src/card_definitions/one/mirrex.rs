pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::SourceEnteredThisTurn, 1),
            ..ActivatedAbility::TAP_ANY_COLOR
        },
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)),
            &[Instruction::create_tokens(Card::from_catalogue_id(6677), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
