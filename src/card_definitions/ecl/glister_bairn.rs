pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
            power: 1,
            toughness: 1,
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Green, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
