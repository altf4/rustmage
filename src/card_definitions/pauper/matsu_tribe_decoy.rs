pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtCombatDamageToCreature,
        &[Instruction::TapEventObjectAndSkipNextUntap],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        one(TargetRule::CREATURE),
        &[Instruction::RequireTargetBlockSource],
    )],
    ..CardRules::EMPTY
};
