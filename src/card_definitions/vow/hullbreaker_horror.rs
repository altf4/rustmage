pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 8),
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Choose no modes.",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Return target spell you do not control to its owner’s hand.",
                    targets: one(TargetRule::SpellKindsControlled {
                        kinds: 0,
                        excluded: 0,
                        relation: 1,
                    }),
                    program: &[Instruction::ReturnSpellToHand],
                },
                SpellMode {
                    text: "Return target nonland permanent to its owner’s hand.",
                    targets: one(TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 0,
                        relation: -1,
                        other: false,
                        nonland: true,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    }),
                    program: &[Instruction::ReturnToHand],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
