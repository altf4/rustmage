// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::grow_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                -1,
                -1,
            ),
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
