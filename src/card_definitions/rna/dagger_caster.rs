// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::OPPOSING_CREATURES,
        BattlefieldGroupEffect::Damage {
            amount: AmountValue::Fixed(1),
            players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
            target_amount: 0,
            exile_if_dies: None,
        },
    )])],
    ..CardRules::EMPTY
};
