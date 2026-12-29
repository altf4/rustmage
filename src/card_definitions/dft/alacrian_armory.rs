// Direct typed behavior from complete pinned Oracle and XMage sources.
const BONUS: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter::YOURS,
    stats: Stats {
        power: 0,
        toughness: 1,
    },
};
const VIGILANCE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter::YOURS,
    source_only: false,
    own_turn: false,
    keywords: Keywords::VIGILANCE,
};
const PERMANENT: TargetRule = TargetRule::your_permanent(0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::StaticModifier(BONUS),
            StaticAbilityFragment::KeywordGrant(VIGILANCE),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &PERMANENT,
                    predicate: &TargetPredicate::Subtype("Mount"),
                },
                TargetRule::Filtered {
                    base: &PERMANENT,
                    predicate: &TargetPredicate::Subtype("Vehicle"),
                },
            ]),
        ),
        program: &[
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Mount",
                skip: 1,
            },
            Instruction::MarkSaddled(Subject::Targets),
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Vehicle",
                skip: 1,
            },
            Instruction::AnimateTargets(AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
