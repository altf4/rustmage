pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 1),
            Instruction::grant_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Warrior")]),
                Keywords::LIFELINK,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
