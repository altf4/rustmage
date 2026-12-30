pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::ZERO.with_self_sacrifice(),
            TargetPlan::up_to(
                4,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            &[Instruction::EXILE],
        )
    }],
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay_generic::<4>(1),
        Instruction::Discover(AmountValue::Fixed(4)),
    ])],
    ..CardRules::EMPTY
};
