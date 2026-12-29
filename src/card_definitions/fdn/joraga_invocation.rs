// Direct typed behavior from complete pinned Oracle and XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 3, 3),
            Instruction::RequireBlocks(CreatureFilter::YOURS),
        ],
    ),
    ..CardRules::EMPTY
};
