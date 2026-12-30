const PAIR: MeldPair = MeldPair {
    source: Card(16542),
    partner: Card(16547),
    combined: Card(16564),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            guard: StepGuard::OwnSourceAndNamedCreature(PAIR.partner),
        },
        &[Instruction::MeldIfOwned(
            PAIR,
            MeldCondition::OwnedPair(rustmage_core::PermanentType::Creature),
        )],
    )],
    ..CardRules::EMPTY
};
