pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::draw(1)]),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
        ),
        ActivatedAbility::loyalty(
            -8,
            one(TargetRule::OPPONENT),
            &[Instruction::PhaseOutTargetPlayerCreaturesUntilNextTurnEnd],
        ),
    ],
    ..CardRules::EMPTY
};
