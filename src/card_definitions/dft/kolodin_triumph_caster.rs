// Filter each actual entrant, including a modified source only if it really has the subtype.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Mount"),
                ..CreatureFilter::YOURS
            },
            Keywords::HASTE,
        )),
        StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Vehicle"),
                ..CreatureFilter::YOURS
            },
            Keywords::HASTE,
        )),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Mount"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::MarkSaddled(Subject::Entering)],
        },
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Vehicle"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::AnimateSubject {
                subject: Subject::Entering,
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
