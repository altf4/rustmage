// Direct Oracle/XMage port: saved controller and independently optional searches.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(LAND_KIND),
                predicate: &TargetPredicate::Nonbasic,
            }),
            &[Instruction::DestroyLandAndSearch],
        ),
    ],
    ..CardRules::EMPTY
};
