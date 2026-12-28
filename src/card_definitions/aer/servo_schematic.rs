use crate::engine::Zone;

const CREATE_SERVO: &[Instruction] = &[Instruction::CreateTokens {
    token: Card(5487),
    amount: 1,
    tapped: false,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: CREATE_SERVO,
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard],
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: CREATE_SERVO,
        },
    ],
    ..CardRules::EMPTY
};
