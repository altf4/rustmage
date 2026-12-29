pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::TAP
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(8985), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::Mill(
                PlayerSet::Opponent,
                MillAmount::Amount(AmountValue::Stat(StatValue::LifeGainedThisTurn)),
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(4)),
            TargetPlan::exactly(
                4,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            &[Instruction::EXILE, Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
