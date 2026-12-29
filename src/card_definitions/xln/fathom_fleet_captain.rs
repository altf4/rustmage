pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Pirate"),
                    other: true,
                    cards_only: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        },
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
            Instruction::create_tokens(Card::from_catalogue_id(17203), 1),
        ],
    )],
    ..CardRules::EMPTY
};
