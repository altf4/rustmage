// Full Oracle; the player is the sole target, not any attacking creature.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::ExileAttackingCreatures(PlayerSet::Targeted),
            Instruction::may_for(PlayerSet::Targeted, 1),
            Instruction::SearchTargetPlayerMovedCount(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                0,
                true,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
