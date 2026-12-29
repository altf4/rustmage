pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::ARTIFACT),
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::ENCHANTMENT),
            TargetSpec::up_to(1, TargetRule::PLANESWALKER),
            TargetSpec::up_to(1, TargetRule::LAND),
        ]),
        &[Instruction::ExileTargetsReplaceWithSharedTypes],
    ),
    ..CardRules::EMPTY
};
