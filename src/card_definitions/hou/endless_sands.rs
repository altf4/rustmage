pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::EXILE_LINKED],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            &[Instruction::ReturnLinkedExiledCreaturesToBattlefield],
        ),
    ],
    ..CardRules::EMPTY
};
