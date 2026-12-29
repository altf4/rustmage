pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOrControlledCreatureTurnedFaceUp,
        &[Instruction::EnteringPowerDamagePlayers(PlayerSet::Opponent)],
    )],
    extras: &CardExtras {
        disguise_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
