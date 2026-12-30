pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnPermanentsWithoutKinds(
            CREATURE_KIND | LAND_KIND,
        )],
    ),
    ..CardRules::EMPTY
};
