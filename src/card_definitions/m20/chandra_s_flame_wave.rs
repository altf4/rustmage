pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Targeted),
                    target_amount: 0,
                },
            ),
            Instruction::SearchRequiredLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Chandra, Flame's Fury",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
