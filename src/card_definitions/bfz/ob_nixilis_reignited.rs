pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        ActivatedAbility::loyalty(-3, one(TargetRule::CREATURE), &[Instruction::DESTROY]),
        ActivatedAbility::loyalty(
            -8,
            one(TargetRule::OPPONENT),
            &[Instruction::CreateEmblems {
                players: PlayerSet::Targeted,
                factory: Card::from_catalogue_id(18696),
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
