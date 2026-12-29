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
                base: &TargetRule::graveyard(INSTANT_OR_SORCERY, TargetRelation::Any),
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[Instruction::CastTargetedGraveyardFree],
        },
    ],
    ..CardRules::EMPTY
};
