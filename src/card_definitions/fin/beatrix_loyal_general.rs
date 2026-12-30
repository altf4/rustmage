pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::MayAttachAnyControlledEquipment { recipient: 0 }],
    }],
    ..CardRules::EMPTY
};
