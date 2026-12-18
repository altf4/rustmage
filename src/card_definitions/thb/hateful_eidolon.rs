pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            destinations: &[crate::engine::Zone::Graveyard],
            subject: DepartureSubject::Enchanted { by_you: false },
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::DeathEventControlledAuras,
        )],
    }],
    ..CardRules::EMPTY
};
