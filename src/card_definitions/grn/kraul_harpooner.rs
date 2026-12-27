// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                })),
                power: 1,
                toughness: 0,
            },
            Instruction::If {
                guard: StepGuard::SourceCreature,
                skip: 2,
            },
            Instruction::MayIfTargetGroupsPresent {
                groups: &[0],
                skip: 1,
            },
            Instruction::FightSource,
        ],
    }],
    ..CardRules::EMPTY
};
