pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 16,
            relation: CastRelation::You,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
