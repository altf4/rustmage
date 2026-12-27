pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: false,
            },
            object(64),
        ])),
        &[Instruction::DamageTargetPlayerAndTheirCreatures {
            group: 0,
            player_amount: 4,
            creature_amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
