pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupRecipientScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::SourceAttackDeclarationsThisTurn,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::YourMainPhase,
                event: &TriggerCondition::LANDFALL,
            },
            &[Instruction::AdditionalCombatAfterCurrentMainWithTrigger { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
