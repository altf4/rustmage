// Apply the shrink to the resolution cohort and the replacement to each actual death.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2),
            Instruction::ExileOpposingCreaturesThatWouldDieThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
