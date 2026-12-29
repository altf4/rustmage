pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::scry(1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::ExchangeControlSourceAndTarget],
        )
    }],
    ..CardRules::EMPTY
};
