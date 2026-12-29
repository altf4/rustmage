pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::OpponentPartitionsRevealedLibraryPiles(
                AmountValue::Stat(StatValue::ControllerDomain),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
