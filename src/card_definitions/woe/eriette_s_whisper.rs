pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::SelectGroup(1),
            Instruction::CreateRole {
                token: Card(5248),
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
