pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter::CREATURE,
            1,
        )],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::BLACK),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
