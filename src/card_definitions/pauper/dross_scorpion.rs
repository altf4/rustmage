pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            required_kinds: 1 | 16,
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::DIES
        }),
        targets: one(object(16)),
        program: &[Instruction::may(1), Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
