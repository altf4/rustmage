pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::VIGILANCE
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
            },
        )],
    }],
    ..CardRules::EMPTY
};
