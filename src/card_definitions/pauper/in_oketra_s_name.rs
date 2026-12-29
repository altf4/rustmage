pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
            Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Zombie")]),
                1,
                0,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
