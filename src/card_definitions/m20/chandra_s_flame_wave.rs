pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::affect_group(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Targeted),
                    target_amount: 0,
                    exile_if_dies: None,
                },
            ),
            Instruction::SearchRequiredLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Chandra, Flame's Fury",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
