pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(0)),
        &[
            Instruction::PutTargetsInLibrary(LibraryPosition::Bottom),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
