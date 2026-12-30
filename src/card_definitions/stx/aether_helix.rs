const GRAVEYARD_PERMANENT: TargetRule = TargetRule::in_your_graveyard(PERMANENT_KINDS);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PERMANENT),
            TargetSpec::one(GRAVEYARD_PERMANENT),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};
