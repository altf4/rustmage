// The graveyard trigger pays one hybrid mana, then follows its exact source incarnation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::draw(1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::Any,
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: true,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayManaAlternatives {
                costs: &[
                    ManaCost {
                        colored: [1, 0, 0, 0, 0, 0],
                        generic: 0,
                    },
                    ManaCost {
                        colored: [0, 0, 1, 0, 0, 0],
                        generic: 0,
                    },
                ],
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    }],
    ..CardRules::EMPTY
};
