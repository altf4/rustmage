pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::return_controlled(SacrificeFilter::CREATURE, None),
            Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Destroy),
        ],
    ),
    ..CardRules::EMPTY
};
