pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_UPKEEP,
        &[Instruction::Tap(Subject::Attached)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
