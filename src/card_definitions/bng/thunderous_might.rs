pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        // Like Ordeal of Nylea, follow the captured attacker through type changes.
        TriggerCondition::EquippedAttacks,
        &[Instruction::Grow {
            subject: Subject::Attached,
            power: 1,
            toughness: 0,
            amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Red)),
        }],
    )],
    ..CardRules::EMPTY
};
