pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::Any),
            &[Instruction::damage(3), Instruction::TransformSource],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Controller,
                factory: Card::from_catalogue_id(18324),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
