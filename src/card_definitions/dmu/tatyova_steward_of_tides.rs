pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: 2,
                ..CreatureFilter::YOURS
            },
            Keywords::FLYING,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 2,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
                minimum: Some(7),
                maximum: None,
            },
            event: &TriggerCondition::LANDFALL,
        },
        targets: TargetPlan::up_to(1, TargetRule::your_permanent(2)),
        program: &[Instruction::AnimateTargets(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
            base: Some((3, 3)),
            keywords: Keywords::HASTE,
            duration: AnimationDuration::Permanent,
        })],
    }],
    ..CardRules::EMPTY
};
