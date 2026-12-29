// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2),
            Instruction::ExileCreatureCardsFromBattlefieldThisTurn,
            Instruction::ExileAllCreatureDeathsThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
