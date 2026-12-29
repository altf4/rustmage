pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5258),
            amount: AmountValue::Stat(StatValue::NamedCount {
                filter: CountFilter::in_your_graveyard(0),
                name: "Undead Servant",
            }),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
