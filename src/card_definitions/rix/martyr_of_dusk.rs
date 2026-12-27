pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensFor {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5575),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
