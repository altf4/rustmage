pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(5, AttackerFilter::Subtype("Soldier")),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::FLYING,
            },
        )],
    )],
    ..CardRules::EMPTY
};
