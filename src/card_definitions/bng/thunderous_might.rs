pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedAttacks,
        &[Instruction::Grow {
            subject: Subject::Attached,
            power: 1,
            toughness: 0,
            amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Red)),
        }],
    )],
    ..CardRules::EMPTY
};
