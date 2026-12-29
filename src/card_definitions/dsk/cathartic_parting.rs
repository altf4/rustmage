// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::opposing_permanent(16 | 32)),
            TargetSpec::up_to(4, TargetRule::in_your_graveyard(0)),
        ]),
        &[
            Instruction::ShuffleTargetIntoLibrary,
            Instruction::may(1),
            Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Controller,
                cards_group: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
