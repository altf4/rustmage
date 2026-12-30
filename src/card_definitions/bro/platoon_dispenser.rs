pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    other: true,
                    ..CountFilter::controlled(CREATURE_KIND)
                }),
                2,
            ),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::draw(1)],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
            &[Instruction::create_tokens(Card(6973), 1)],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(2, &[ChoiceColor::White; 2])),
    ],
    ..CardRules::EMPTY
};
