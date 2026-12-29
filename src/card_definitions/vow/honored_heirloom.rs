pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::EXILE],
        ),
    ],
    ..CardRules::EMPTY
};
