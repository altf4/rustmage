// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::opposing_permanent(16 | 32)),
            TargetSpec::up_to(4, TargetRule::in_your_graveyard(0)),
        ]),
        &[
            Instruction::ShuffleTargetIntoLibrary,
            Instruction::MayPlayer {
                player: PlayerSet::Controller,
                skip: 1,
            },
            Instruction::ShuffleGraveyardTargetsIntoControllerLibrary { cards_group: 1 },
        ],
    ),
    ..CardRules::EMPTY
};
