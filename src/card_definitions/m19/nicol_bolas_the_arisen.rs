pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(2, TargetPlan::NONE, &[Instruction::draw(2)]),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::damage(10)],
        ),
        ActivatedAbility::loyalty(
            -4,
            one(TargetRule::graveyard(
                CREATURE_KIND | PLANESWALKER_KIND,
                TargetRelation::Any,
            )),
            &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        ),
        ActivatedAbility::loyalty(
            -12,
            one(TargetRule::PLAYER),
            &[Instruction::ExileLibrariesExceptBottom(PlayerSet::Targeted)],
        ),
    ],
    ..CardRules::EMPTY
};
