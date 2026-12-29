pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::FLYING,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ARTIFACT_KIND),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        program: &[
            Instruction::may(2),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
            ),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
        ],
    }],
    ..CardRules::EMPTY
};
