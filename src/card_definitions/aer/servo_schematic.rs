const CREATE_SERVO: &[Instruction] = &[Instruction::create_tokens(Card(5487), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(CREATE_SERVO),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                ..DepartureRule::DIES
            }),
            CREATE_SERVO,
        ),
    ],
    ..CardRules::EMPTY
};
