pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::mill(PlayerSet::Controller, 1)]),
        ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana_and_tap(generic(2))
            },
            TargetPlan::up_to(5, TargetRule::in_your_graveyard(0)),
            &[Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Controller,
                cards_group: 0,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
