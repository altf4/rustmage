// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: 1 | 16,
                },
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::EndTurn,
        ],
    ),
    ..CardRules::EMPTY
};
