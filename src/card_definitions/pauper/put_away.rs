pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::SPELL),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(0)),
        ]),
        &[
            Instruction::Counter,
            Instruction::may(1),
            Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Controller,
                cards_group: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
