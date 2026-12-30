// Complete pinned Oracle, WizardsStaff.java and reusable prowess/equip helpers.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdditionalTriggers {
                scope: AdditionalTriggerScope::EquippedCreature,
                condition: StatValue::Fixed(1),
            }],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        }),
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    activated: &[
        ActivatedAbility::equip_to(
            generic(1),
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Wizard"),
            },
        ),
        ActivatedAbility::equip(generic(3)),
    ],
    ..CardRules::EMPTY
};
