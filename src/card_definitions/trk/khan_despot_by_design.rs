pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
                target_amount: 0,
            },
        )],
    }],
    ..CardRules::EMPTY
};
