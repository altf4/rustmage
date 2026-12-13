pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5347),
                amount: 1,
                tapped: false,
            },
            Instruction::PutCreatureGroupCounters {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Fractal"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }],
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
