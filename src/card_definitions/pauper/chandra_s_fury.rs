pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Player {
                opponent_only: false,
            },
            object(64),
        ])),
        &[Instruction::DamageTargetAndPermanents {
            target_group: 0,
            player_group: 0,
            target_amount: 4,
            permanent_amount: 1,
            kinds: 1,
            excluded_kinds: 0,
        }],
    ),
    ..CardRules::EMPTY
};
