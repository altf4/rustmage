pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::Modify {
            power: 1,
            toughness: 0,
            amount: AmountValue::Fixed(1),
            keywords: Keywords::HASTE,
        },
    )])],
    extras: &CardExtras {
        adventure_identity: Some("Imodane's Recruiter // Train Troops"),
        adventure_spell: Some(Card(5199)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
