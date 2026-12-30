pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::mill(PlayerSet::Controller, 2)]),
        ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            TargetPlan::Single(TargetSpec::up_to(
                usize::MAX,
                TargetRule::in_your_graveyard(0),
            )),
            &[Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Controller,
                cards_group: 0,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
