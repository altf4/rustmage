pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTransforms,
        &[Instruction::affect_group(
            BattlefieldGroup::OTHER_CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(3),
                players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        )],
    )],
    ..CardRules::EMPTY
};
