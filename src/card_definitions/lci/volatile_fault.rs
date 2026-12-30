pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(LAND_KIND),
                predicate: &TargetPredicate::Nonbasic,
            }),
            &[
                Instruction::DestroyLandThenControllerMaySearch,
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
