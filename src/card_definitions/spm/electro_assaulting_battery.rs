pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RetainManaColor(ChoiceColor::Red)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[
                Instruction::may(1),
                Instruction::PayXReflexive { ability: 2 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::damage_amount(AmountValue::ChosenX)],
        },
    ],
    ..CardRules::EMPTY
};
