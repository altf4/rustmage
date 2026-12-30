pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)),
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(6)),
            one(TargetRule::in_your_graveyard(0)),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    ..CardRules::EMPTY
};
