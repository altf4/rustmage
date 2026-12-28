// Direct typed behavior from pinned Oracle and XMage sources.
const DAMAGE_TO_COUNTERS: ReplacementSpec =
    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DAMAGE_TO_COUNTERS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: 1,
        }],
    }],
    extras: &CardExtras {
        replacement_effects: &[DAMAGE_TO_COUNTERS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
