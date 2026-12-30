pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfBecomesTapped,
            guard: StepGuard::SourceEnchantedOrEquipped,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(9300), 1)],
    )],
    ..CardRules::EMPTY
};
