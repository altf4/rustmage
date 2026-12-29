const FALL_COUNTER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 1 },
    targets: TargetPlan::up_to(1, TargetRule::CREATURE),
    program: &[Instruction::put_counters(
        Subject::Targets,
        CounterKind::PlusOne,
        1,
    )],
};
const FALL_EXILE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 3 },
    targets: one(TargetRule::OPPONENT),
    program: &[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature,
        players: PlayerSet::Controller,
        filter: SacrificeFilter::CREATURE,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    }],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        FALL_COUNTER,
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            ..FALL_COUNTER
        },
        FALL_EXILE,
    ],
    ..CardRules::EMPTY
};
