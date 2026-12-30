// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::ReturnCreaturesWithoutSubtypes(&[
            "Merfolk",
            "Kraken",
            "Leviathan",
            "Octopus",
            "Serpent",
        ])],
    )],
    ..CardRules::EMPTY
};
