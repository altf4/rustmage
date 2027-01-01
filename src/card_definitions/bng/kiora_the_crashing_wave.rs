pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::opposing_permanent(0)),
            &[Instruction::PreventDamageFromAndToTargetsUntilNextTurn],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[
                Instruction::draw(1),
                Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
            ],
        ),
        ActivatedAbility::loyalty(
            -5,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(19709))],
        ),
    ],
    ..CardRules::EMPTY
};
