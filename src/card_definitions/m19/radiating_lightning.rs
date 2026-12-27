// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::DamageTargetPlayerAndTheirCreatures {
            group: 0,
            player_amount: 3,
            creature_amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
