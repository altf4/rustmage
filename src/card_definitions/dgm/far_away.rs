pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(19998),
            Card::from_catalogue_id(19999),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
