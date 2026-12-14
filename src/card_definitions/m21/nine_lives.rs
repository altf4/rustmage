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
        TriggeredAbility {
            condition: TriggerCondition::StateCounterAtLeast {
                kind: CounterKind::Incarnation,
                minimum: 9,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::Controller)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[PREVENTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
