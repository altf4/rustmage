const OWN_GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(1),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &OWN_GRAVEYARD,
                        predicate: &TargetPredicate::Legendary,
                    },
                    TargetRule::Filtered {
                        base: &OWN_GRAVEYARD,
                        predicate: &TargetPredicate::Subtype("Rat"),
                    },
                ]),
                min: 0,
                max: 1,
            }),
            program: &[Instruction::ExileTargetCopyCastPaid],
        },
    ],
    ..CardRules::EMPTY
};
