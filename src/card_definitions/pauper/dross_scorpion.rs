pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            required_kinds: CREATURE_KIND | ARTIFACT_KIND,
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::DIES
        }),
        targets: one(TargetRule::ARTIFACT),
        program: &[Instruction::may(1), Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
