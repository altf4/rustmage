pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::your_permanent(LAND_KIND)),
        ]),
        &[
            Instruction::damage(6),
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
            Instruction::create_tapped_tokens(Card::from_catalogue_id(6009), 1),
        ],
    ),
    ..CardRules::EMPTY
};
