const CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
const PERMANENT: TargetRule = TargetRule::in_your_graveyard(PERMANENT_KINDS);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, CREATURE),
            TargetSpec::up_to(1, PERMANENT),
        ]),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};
