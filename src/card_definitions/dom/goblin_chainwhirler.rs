pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::OPPOSING_CREATURES_OR_PLANESWALKERS,
        BattlefieldGroupEffect::Damage {
            amount: AmountValue::Fixed(1),
            players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
            target_amount: 0,
            exile_if_dies: None,
        },
    )])],
    ..CardRules::EMPTY
};
