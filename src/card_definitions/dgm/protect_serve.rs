pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::grow(Subject::Targets, 2, 4),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, -6, 0),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(20037),
            Card::from_catalogue_id(20038),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
