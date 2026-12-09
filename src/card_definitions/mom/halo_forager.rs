pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayXReflexive { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 4 | 8,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[Instruction::CastTargetedGraveyardFree],
        },
    ],
    ..CardRules::EMPTY
};
