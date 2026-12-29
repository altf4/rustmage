pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage_amount(
            AmountValue::DamageReceivedAmount,
        )],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::FightSource],
    )],
    ..CardRules::EMPTY
};
