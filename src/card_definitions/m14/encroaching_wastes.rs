pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::permanent(LAND_KIND, TargetRelation::Any),
                predicate: &TargetPredicate::Nonbasic,
            }),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
