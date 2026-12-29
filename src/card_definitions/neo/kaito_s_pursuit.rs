pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::grant_group(
                BattlefieldGroup::Matching(&[
                    BattlefieldFilter {
                        subtype: Some("Ninja"),
                        ..BattlefieldFilter::YOURS
                    },
                    BattlefieldFilter {
                        subtype: Some("Rogue"),
                        ..BattlefieldFilter::YOURS
                    },
                ]),
                Keywords::MENACE,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
