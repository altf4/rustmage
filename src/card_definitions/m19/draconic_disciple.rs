pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(7)).with_self_sacrifice(),
            &[Instruction::create_tokens(Card(5288), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
