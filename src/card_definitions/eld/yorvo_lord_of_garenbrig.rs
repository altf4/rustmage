const ADD: Instruction = Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 4,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::CreatureWithColor(ChoiceColor::Green)),
        &[
            ADD,
            Instruction::IfEnteringPowerGreaterThanSource { skip: 1 },
            ADD,
        ],
    )],
    ..CardRules::EMPTY
};
