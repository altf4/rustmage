// Complete printed obligations from the pinned Oracle and full XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Storied],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ConditionalWard {
                condition: StatValue::HasEnduringStory,
                filter: CountFilter::controlled(CREATURE_KIND | ARTIFACT_KIND),
                ability: 0,
            }],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Related,
        )],
    )],
    ..CardRules::EMPTY
};
