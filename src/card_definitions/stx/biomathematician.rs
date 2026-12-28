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
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Fractal"),
                    ..CreatureFilter::YOURS
                }]),
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
