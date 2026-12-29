pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                2,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
