pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentDamaged {
            relation: CastRelation::You,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(
            AmountValue::DamageReceivedAmount,
        )],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
