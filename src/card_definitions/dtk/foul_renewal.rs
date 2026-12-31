pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::ReturnGraveyardTargetAndShrink {
            returned_group: 0,
            creature_group: 1,
        }],
    ),

    ..CardRules::EMPTY
};
