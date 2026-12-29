const PREVENTION: ReplacementSpec =
    ReplacementSpec::PreventControllerDamageWithCounterPerSource(CounterKind::Incarnation);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HEXPROOF,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENTION)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::StateCounterAtLeast {
                kind: CounterKind::Incarnation,
                minimum: 9,
            },
            &[Instruction::ExileBattlefieldSource],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::LoseGame(PlayerSet::Controller)],
        ),
    ],
    ..CardRules::EMPTY
};
