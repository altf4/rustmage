pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_TWO_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
