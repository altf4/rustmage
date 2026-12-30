const LIMIT: ReplacementSpec = ReplacementSpec::FirstPoisonCountersToController;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, LIMIT)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::ResolveDelayedReturn],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DelayTargetEvent {
            event: DelayedTargetEvent::DiesOnce,
            ability: 0,
        }],
    )],
    ..CardRules::EMPTY
};
