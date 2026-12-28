const ADD: Instruction = Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 4,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::CreatureWithColor(
            ChoiceColor::Green,
        )),
        targets: TargetPlan::NONE,
        program: &[
            ADD,
            Instruction::IfEnteringPowerGreaterThanSource { skip: 1 },
            ADD,
        ],
    }],
    ..CardRules::EMPTY
};
