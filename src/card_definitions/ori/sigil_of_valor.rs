pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(1))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacksAlone,
        &[Instruction::Grow {
            subject: Subject::Attached,
            amount: AmountValue::CountExceptSubject {
                filter: CountFilter::controlled(CREATURE_KIND),
                subject: Subject::Attached,
            },
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
