const GRAVEYARD_PERMANENT: TargetRule = TargetRule::in_your_graveyard(PERMANENT_KINDS);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(0)),
            TargetSpec::one(GRAVEYARD_PERMANENT),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::ReturnToHand,
            Instruction::SelectGroup(1),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};
