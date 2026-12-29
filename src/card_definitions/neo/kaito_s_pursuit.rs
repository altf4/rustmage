pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::affect_group(
                &[
                    BattlefieldFilter {
                        subtype: Some("Ninja"),
                        ..BattlefieldFilter::YOURS
                    },
                    BattlefieldFilter {
                        subtype: Some("Rogue"),
                        ..BattlefieldFilter::YOURS
                    },
                ],
                BattlefieldGroupEffect::Grant(Keywords::MENACE),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
