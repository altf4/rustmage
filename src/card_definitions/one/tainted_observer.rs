pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    )],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
