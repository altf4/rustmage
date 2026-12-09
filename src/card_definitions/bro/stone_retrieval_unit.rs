pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensFor {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(6972),
            amount: 1,
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
