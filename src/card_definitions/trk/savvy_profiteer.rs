// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)),
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
