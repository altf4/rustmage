pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::scry(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND))),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
