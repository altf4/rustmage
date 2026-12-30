pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
            ..DepartureRule::ANY
        })),
        &[Instruction::ReturnEventCardToHand],
    )],
    ..CardRules::EMPTY
};
